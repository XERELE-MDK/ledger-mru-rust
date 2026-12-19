//! Currencies other than the book's (MRU): accounts held in EUR, USD or JPY,
//! exchange rates, revaluation. Same rules as the Android app (lib/fx.dart
//! and the 1.4 part of lib/model.dart).
//!
//! A rate is always "MRU for one unit" (1 EUR = 43.88 MRU). Rates are not part
//! of the ledger file: each entry carries the rate it used, as the ratio of its
//! MRU amount to its currency amount (`Line::fx`). No network here: the app
//! downloads the JSON and hands it to [`rates_from_er_api`] / [`rates_from_cdn`].

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{f0, f2, new_entry_id, now_ms, Account, AccountType, Book, Entry, Line, Tombstone};

/// Currencies an account can be held in.
pub const CURRENCIES: [&str; 3] = ["EUR", "USD", "JPY"];

/// Decimals of each currency (the yen has none).
pub fn decimals_of(cur: &str) -> u32 {
    if cur == "JPY" { 0 } else { 2 }
}

/// Rounds to the currency's smallest unit.
pub fn round_cur(v: f64, cur: &str) -> f64 {
    let k = if decimals_of(cur) == 0 { 1.0 } else { 100.0 };
    (v * k).round() / k
}

/// Rounds to the khoums, as every MRU amount is stored.
pub fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// "1,200.50 €" · "$1,200.50" · "¥15,000".
pub fn fmt_cur(v: f64, cur: &str) -> String {
    let n = if decimals_of(cur) == 0 { f0(v) } else { f2(v, true) };
    let (neg, abs) = match n.strip_prefix('−') {
        Some(rest) => ("−", rest.to_string()),
        None => ("", n.clone()),
    };
    match cur {
        "EUR" => format!("{n} €"),
        "USD" => format!("{neg}${abs}"),
        "JPY" => format!("{neg}¥{abs}"),
        _ => format!("{n} {cur}"),
    }
}

/// "43.8771" · "0.253412": enough digits for the yen as for the euro.
pub fn fmt_rate(r: f64) -> String {
    let s = if r >= 10.0 { format!("{r:.4}") } else { format!("{r:.6}") };
    s.trim_end_matches('0').trim_end_matches('.').to_string()
}

/// Rates by date, "YYYY-MM-DD" → currency → MRU for one unit. Kept on the
/// device (rates.json next to ledger.json), never in the ledger file.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rates {
    #[serde(rename = "byDate", default)]
    pub by_date: BTreeMap<String, BTreeMap<String, f64>>,
    /// "online" or "manual", per date.
    #[serde(rename = "sourceOf", default)]
    pub source_of: BTreeMap<String, String>,
}

impl Rates {
    /// Date of the rate of `cur` on `date`, or the last one known before.
    pub fn date_of(&self, cur: &str, date: &str) -> Option<&str> {
        self.by_date.iter().rev().find(|(d, r)| d.as_str() <= date && r.contains_key(cur)).map(|(d, _)| d.as_str())
    }

    pub fn at(&self, cur: &str, date: &str) -> Option<f64> {
        self.date_of(cur, date).and_then(|d| self.by_date[d].get(cur).copied())
    }

    pub fn latest(&self) -> Option<&str> {
        self.by_date.keys().next_back().map(|s| s.as_str())
    }

    pub fn put(&mut self, date: &str, rates: &BTreeMap<String, f64>, source: &str) {
        let day = self.by_date.entry(date.into()).or_default();
        for (c, v) in rates {
            if *v > 0.0 && v.is_finite() {
                day.insert(c.clone(), *v);
            }
        }
        self.source_of.insert(date.into(), source.into());
    }

    /// A damaged cache is only a cache: it reads as empty.
    pub fn from_json(s: &str) -> Rates {
        serde_json::from_str(s).unwrap_or_default()
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("rates serialize")
    }
}

/// URLs to try for the rates of `date` (`today` = latest), in order.
pub fn rate_urls(date: &str, today: &str) -> Vec<String> {
    let tag = if date == today { "latest" } else { date };
    let mut v = Vec::new();
    if date == today {
        v.push("https://open.er-api.com/v6/latest/MRU".to_string());
    }
    v.push(format!("https://cdn.jsdelivr.net/npm/@fawazahmed0/currency-api@{tag}/v1/currencies/mru.json"));
    v.push(format!("https://{tag}.currency-api.pages.dev/v1/currencies/mru.json"));
    v
}

fn invert(per_mru: &serde_json::Value, lower: bool) -> Option<BTreeMap<String, f64>> {
    let mut out = BTreeMap::new();
    for c in CURRENCIES {
        let key = if lower { c.to_lowercase() } else { c.to_string() };
        let v = per_mru.get(&key)?.as_f64().filter(|v| *v > 0.0)?;
        out.insert(c.to_string(), 1.0 / v);
    }
    Some(out)
}

/// Rates from an answer of open.er-api.com (`/v6/latest/MRU`).
pub fn rates_from_er_api(json: &str) -> Option<BTreeMap<String, f64>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    if v.get("result")?.as_str()? != "success" {
        return None;
    }
    invert(v.get("rates")?, false)
}

/// Rates from an answer of the currency-api (`…/currencies/mru.json`).
pub fn rates_from_cdn(json: &str) -> Option<BTreeMap<String, f64>> {
    let v: serde_json::Value = serde_json::from_str(json).ok()?;
    invert(v.get("mru")?, true)
}

/// Rates from whichever source `url` is.
pub fn rates_from(url: &str, json: &str) -> Option<BTreeMap<String, f64>> {
    if url.contains("open.er-api.com") { rates_from_er_api(json) } else { rates_from_cdn(json) }
}

/// One currency account to revalue.
#[derive(Clone, Debug, PartialEq)]
pub struct Revaluation {
    pub id: String,
    pub cur: String,
    /// Signed balance in the currency (debit +).
    pub fx: f64,
    pub rate: f64,
    /// Raw MRU balance in the book.
    pub book: f64,
    /// What to add to the raw MRU balance (> 0 = exchange gain).
    pub diff: f64,
}

impl Book {
    /// Signed balance of `id` in its own currency (debit +) up to `to`.
    pub fn fx_raw_bal(&self, id: &str, to: &str) -> f64 {
        self.entries.iter().filter(|e| e.date.as_str() <= to).flat_map(|e| &e.lines).filter(|l| l.a == id).map(Line::fx_raw).sum()
    }

    /// "1,200.00 €" on the account's normal side, or None for an MRU account.
    pub fn fx_bal_text(&self, a: &Account, to: &str) -> Option<String> {
        a.foreign().then(|| fmt_cur(Book::normal_bal(a, self.fx_raw_bal(&a.id, to)), &a.cur))
    }

    pub fn has_foreign(&self) -> bool {
        self.accounts.iter().any(Account::foreign)
    }

    /// Currency accounts at `date`'s rate against their MRU value in the book.
    pub fn revaluation(&self, rates: &Rates, date: &str) -> Vec<Revaluation> {
        let mut out = Vec::new();
        for a in self.sorted_accounts() {
            if !a.foreign() {
                continue;
            }
            let Some(rate) = rates.at(&a.cur, date) else { continue };
            let fx = self.fx_raw_bal(&a.id, date);
            let book = self.raw_bal(&a.id, date);
            let diff = round2(round2(fx * rate) - book);
            if diff.abs() >= 0.005 {
                out.push(Revaluation { id: a.id.clone(), cur: a.cur.clone(), fx, rate, book, diff });
            }
        }
        out
    }

    /// Records the revaluation at `date`, one entry per account, against
    /// "Exchange gains" (766) / "Exchange losses" (666), created when missing.
    pub fn revalue(&mut self, rates: &Rates, date: &str) -> usize {
        let rows = self.revaluation(rates, date);
        if rows.is_empty() {
            return 0;
        }
        let gain = self.fx_account(AccountType::Income, "766", "fx-gain", "Exchange gains");
        let loss = self.fx_account(AccountType::Expense, "666", "fx-losses", "Exchange losses");
        for r in &rows {
            let d = r.diff;
            let lines = if d > 0.0 {
                vec![Line { a: r.id.clone(), dr: d, cr: 0.0, fx: Some(0.0) }, Line { a: gain.clone(), dr: 0.0, cr: d, fx: None }]
            } else {
                vec![Line { a: loss.clone(), dr: -d, cr: 0.0, fx: None }, Line { a: r.id.clone(), dr: 0.0, cr: -d, fx: Some(0.0) }]
            };
            self.entries.push(Entry { id: new_entry_id(), date: date.into(), memo: format!("Revaluation {} ({})", self.name_of(&r.id), r.cur), lines });
        }
        rows.len()
    }

    fn fx_account(&mut self, kind: AccountType, code: &str, id: &str, name: &str) -> String {
        if let Some(a) = self.accounts.iter().find(|a| a.code == code && a.kind == kind).or_else(|| self.account(id)) {
            return a.id.clone();
        }
        let taken = self.accounts.iter().any(|a| a.code == code);
        self.accounts.push(Account {
            id: id.into(),
            name: name.into(),
            kind,
            budget: 0.0,
            updated_at: now_ms(),
            code: if taken { String::new() } else { code.into() },
            cur: String::new(),
        });
        self.deleted_accounts.retain(|t: &Tombstone| t.id != id);
        id.into()
    }

    /// Sets the currency of an account ("" = MRU). Refused once entries use
    /// it, and for anything but assets and liabilities.
    pub fn set_currency(&mut self, id: &str, cur: &str) -> Result<(), String> {
        let cur = cur.trim().to_uppercase();
        let in_use = self.account_in_use(id);
        let a = self.accounts.iter_mut().find(|a| a.id == id).ok_or("No such account.")?;
        if a.cur == cur {
            return Ok(());
        }
        if in_use {
            return Err("This account has entries: its currency can no longer change.".into());
        }
        if !cur.is_empty() && !matches!(a.kind, AccountType::Asset | AccountType::Liability) {
            return Err("Only assets and debts can be held in a currency.".into());
        }
        if !cur.is_empty() && !CURRENCIES.contains(&cur.as_str()) {
            return Err("Unknown currency.".into());
        }
        a.cur = cur;
        a.updated_at = now_ms();
        Ok(())
    }
}

/// Same entry, except that `b` lost the currency amounts of `a` (it went
/// through a version before 1.4).
pub fn same_but_fx(a: &Entry, b: &Entry) -> bool {
    a.id == b.id
        && a.date == b.date
        && a.memo == b.memo
        && a.lines.len() == b.lines.len()
        && a.lines.iter().zip(&b.lines).all(|(x, y)| x.a == y.a && x.dr == y.dr && x.cr == y.cr && (y.fx.is_none() || x.fx == y.fx))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> Book {
        let mut b = Book::from_json(
            r#"{"accounts":[
              {"id":"eur","name":"Euros","type":"asset","cur":"EUR"},
              {"id":"cash","name":"Cash","type":"asset"},
              {"id":"loan","name":"Loan","type":"liability","cur":"USD"},
              {"id":"cap","name":"Capital","type":"equity"}],
             "entries":[
              {"id":"e1","date":"2026-12-01","memo":"Buy euros","lines":[{"a":"eur","dr":4300,"cr":0,"fx":100},{"a":"cash","dr":0,"cr":4300}]},
              {"id":"e2","date":"2026-12-02","memo":"Loan","lines":[{"a":"cash","dr":2000,"cr":0},{"a":"loan","dr":0,"cr":2000,"fx":50}]},
              {"id":"e3","date":"2026-12-01","memo":"Capital","lines":[{"a":"cash","dr":10000,"cr":0},{"a":"cap","dr":0,"cr":10000}]}]}"#,
        )
        .unwrap();
        b.khoums = false;
        b
    }

    fn rates(date: &str, eur: f64, usd: f64) -> Rates {
        let mut r = Rates::default();
        r.put(date, &BTreeMap::from([("EUR".to_string(), eur), ("USD".to_string(), usd)]), "manual");
        r
    }

    #[test]
    fn formats() {
        assert_eq!(fmt_cur(1200.5, "EUR"), "1,200.50 €");
        assert_eq!(fmt_cur(-15.0, "USD"), "−$15.00");
        assert_eq!(fmt_cur(15000.0, "JPY"), "¥15,000");
        assert_eq!(round_cur(10.456, "EUR"), 10.46);
        assert_eq!(round_cur(10.6, "JPY"), 11.0);
        assert_eq!(fmt_rate(43.877123), "43.8771");
        assert_eq!(fmt_rate(0.253412), "0.253412");
    }

    #[test]
    fn file_format() {
        let b = book();
        assert_eq!(b.account("eur").unwrap().cur, "EUR");
        assert_eq!(b.entries[0].lines[0].fx, Some(100.0));
        let json = b.to_json();
        assert!(json.contains("\"cur\": \"EUR\""));
        assert!(!json.contains("\"fx\": null"), "no fx key on MRU lines");
        let bad_cur = json.replace("\"cur\": \"EUR\"", "\"cur\": \"euro\"");
        assert!(Book::from_json(&bad_cur).is_err());
        let neg = json.replacen("\"fx\": 100.0", "\"fx\": -1.0", 1);
        assert!(Book::from_json(&neg).is_err());
    }

    #[test]
    fn balances_in_the_account_currency() {
        let b = book();
        assert_eq!(b.fx_raw_bal("eur", "9999-12-31"), 100.0);
        assert_eq!(b.fx_raw_bal("loan", "9999-12-31"), -50.0);
        assert_eq!(b.fx_bal_text(b.account("eur").unwrap(), "9999-12-31").as_deref(), Some("100.00 €"));
        assert_eq!(b.fx_bal_text(b.account("loan").unwrap(), "9999-12-31").as_deref(), Some("$50.00"));
        assert_eq!(b.fx_bal_text(b.account("cash").unwrap(), "9999-12-31"), None);
    }

    #[test]
    fn gain_on_what_one_has_loss_on_what_one_owes() {
        let mut b = book();
        let r = rates("2026-12-31", 44.0, 41.0);
        let rows = b.revaluation(&r, "2026-12-31");
        assert_eq!(rows.iter().map(|r| (r.id.as_str(), r.diff)).collect::<Vec<_>>(), [("eur", 100.0), ("loan", -50.0)]);
        assert_eq!(b.revalue(&r, "2026-12-31"), 2);
        let gain = b.accounts.iter().find(|a| a.code == "766").unwrap();
        assert_eq!(gain.kind, AccountType::Income);
        assert_eq!(b.accounts.iter().find(|a| a.code == "666").unwrap().kind, AccountType::Expense);
        assert_eq!(b.raw_bal("eur", "2026-12-31"), 4400.0);
        assert_eq!(b.raw_bal("loan", "2026-12-31"), -2050.0);
        assert_eq!(b.fx_raw_bal("eur", "2026-12-31"), 100.0);
        assert!(b.revaluation(&r, "2026-12-31").is_empty());
        let bs = b.balance_sheet("2026-12-31");
        assert!((bs.total_assets - bs.total_equity - bs.total_liabilities).abs() < 0.001);
        // Again later: the same gain / loss accounts.
        let mut r2 = r.clone();
        r2.put("2027-01-31", &BTreeMap::from([("EUR".to_string(), 43.5)]), "online");
        assert_eq!(b.revalue(&r2, "2027-01-31"), 1);
        assert_eq!(b.accounts.iter().filter(|a| a.code == "666").count(), 1);
        assert_eq!(b.raw_bal("eur", "2027-01-31"), 4350.0);
    }

    #[test]
    fn rates_cache_and_sources() {
        let mut r = Rates::default();
        r.put("2026-12-01", &BTreeMap::from([("EUR".to_string(), 43.0)]), "manual");
        r.put("2026-12-10", &BTreeMap::from([("EUR".to_string(), 44.0)]), "online");
        assert_eq!(r.at("EUR", "2026-11-30"), None);
        assert_eq!(r.at("EUR", "2026-12-05"), Some(43.0));
        assert_eq!(r.at("EUR", "2026-12-31"), Some(44.0));
        assert_eq!(Rates::from_json(&r.to_json()), r);
        assert_eq!(Rates::from_json("not json"), Rates::default());

        let er = r#"{"result":"success","rates":{"EUR":0.022791,"USD":0.024392,"JPY":3.946364}}"#;
        let x = rates_from_er_api(er).unwrap();
        assert!((x["EUR"] - 43.877).abs() < 0.001);
        let cdn = r#"{"date":"2026-12-01","mru":{"eur":0.0225,"usd":0.025,"jpy":4.0}}"#;
        assert_eq!(rates_from_cdn(cdn).unwrap()["USD"], 40.0);
        assert_eq!(rates_from_er_api(r#"{"result":"error"}"#), None);
        assert_eq!(rate_urls("2026-12-19", "2026-12-19")[0], "https://open.er-api.com/v6/latest/MRU");
        assert!(rate_urls("2026-12-01", "2026-12-19")[0].contains("currency-api@2026-12-01"));
    }

    #[test]
    fn currency_is_fixed_once_used() {
        let mut b = book();
        assert!(b.set_currency("eur", "USD").is_err());
        let id = b.save_account(None, "Yen", AccountType::Asset, "", "").unwrap();
        b.set_currency(&id, "jpy").unwrap();
        assert_eq!(b.account(&id).unwrap().cur, "JPY");
        let id2 = b.save_account(None, "Food", AccountType::Expense, "", "").unwrap();
        assert!(b.set_currency(&id2, "EUR").is_err());
    }

    #[test]
    fn merge_with_versions_before_1_4() {
        let b = book();
        let mut old = b.clone();
        for e in &mut old.entries {
            for l in &mut e.lines {
                l.fx = None;
            }
        }
        let eur = old.accounts.iter_mut().find(|a| a.id == "eur").unwrap();
        eur.cur.clear();
        eur.name = "Euro cash".into();
        eur.updated_at = now_ms() + 1000;
        let (m, r) = b.merge(&old);
        assert_eq!(r.conflicts, 0);
        assert_eq!(m.account("eur").unwrap().name, "Euro cash");
        assert_eq!(m.account("eur").unwrap().cur, "EUR");
        assert_eq!(m.fx_raw_bal("eur", "9999-12-31"), 100.0);
        let mut other = b.clone();
        other.entries[0].lines[0].fx = Some(99.0);
        assert_eq!(b.merge(&other).1.conflicts, 1);
    }

    #[test]
    fn csv_gets_currency_columns() {
        let b = book();
        let csv = b.journal_csv();
        let head = csv.lines().next().unwrap();
        assert!(head.ends_with("Amount in currency,Currency"));
        assert!(csv.contains("100.00,EUR"));
    }
}
