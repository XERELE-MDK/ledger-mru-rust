//! Chart of accounts (classes 1 to 7, as in the French / Mauritanian plan),
//! income statement, balance sheet and CSV export of the journal.
//!
//! Same rules as the Android app (`model.dart`, `csv.dart`).

use std::cmp::Ordering;
use std::collections::HashMap;

use crate::{Account, AccountType, Book};

/// Usual class of a type when an account has no number.
pub fn default_class(kind: AccountType) -> u8 {
    match kind {
        AccountType::Asset => 5,
        AccountType::Liability | AccountType::Equity => 1,
        AccountType::Income => 7,
        AccountType::Expense => 6,
    }
}

/// Classes an account of each type may be numbered in.
pub fn allowed_classes(kind: AccountType) -> &'static [u8] {
    match kind {
        AccountType::Asset => &[2, 3, 4, 5],
        AccountType::Liability => &[1, 4, 5],
        AccountType::Equity => &[1],
        AccountType::Income => &[7],
        AccountType::Expense => &[6],
    }
}

/// Where new numbers of each type start ("60" → 601, 602…).
fn code_prefix(kind: AccountType) -> &'static str {
    match kind {
        AccountType::Asset => "51",
        AccountType::Liability => "16",
        AccountType::Equity => "10",
        AccountType::Income => "70",
        AccountType::Expense => "60",
    }
}

pub fn class_name(c: u8) -> &'static str {
    match c {
        1 => "Capital and long-term debts",
        2 => "Fixed assets",
        3 => "Stocks",
        4 => "Third parties",
        5 => "Cash and bank",
        6 => "Expenses",
        _ => "Income",
    }
}

impl Account {
    /// Class in the chart of accounts: the first digit of the number, or the
    /// usual class of the type.
    pub fn class(&self) -> u8 {
        match self.code.bytes().next() {
            Some(d @ b'1'..=b'7') => d - b'0',
            _ => default_class(self.kind),
        }
    }

    /// "512 Bank account" when numbered, else the name.
    pub fn label(&self) -> String {
        if self.code.is_empty() { self.name.clone() } else { format!("{} {}", self.code, self.name) }
    }
}

/// Numbered accounts first, in number order ("512" < "5128" < "517").
pub fn by_code(a: &Account, b: &Account) -> Ordering {
    a.code.is_empty().cmp(&b.code.is_empty()).then_with(|| a.code.cmp(&b.code))
}

/// Why `code` cannot number an account of `kind`, or None when it can.
/// `others` are the numbers used by the other accounts.
pub fn code_problem(code: &str, kind: AccountType, others: &[&str]) -> Option<String> {
    if code.is_empty() {
        return None;
    }
    let ok = code.len() <= 8 && code.bytes().all(|b| b.is_ascii_digit()) && (b'1'..=b'7').contains(&code.as_bytes()[0]);
    if !ok {
        return Some("An account number is made of digits and starts with 1 to 7.".into());
    }
    let allowed = allowed_classes(kind);
    if !allowed.contains(&(code.as_bytes()[0] - b'0')) {
        let list: Vec<String> = allowed.iter().map(u8::to_string).collect();
        return Some(format!("An account of type {} is numbered in class {}.", kind.label().to_lowercase(), list.join(", ")));
    }
    if others.contains(&code) {
        return Some(format!("Number {code} is already used by another account."));
    }
    None
}

/// First free number for a new account of `kind` ("601", then "602"…).
pub fn suggest_code(kind: AccountType, used: &[&str]) -> String {
    let p = code_prefix(kind);
    (1..).map(|i| format!("{p}{i}")).find(|c| !used.contains(&c.as_str())).unwrap()
}

/// Income and expense accounts over a period.
#[derive(Debug, Default)]
pub struct IncomeStatement {
    pub income: Vec<(Account, f64)>,
    pub expense: Vec<(Account, f64)>,
    pub total_income: f64,
    pub total_expense: f64,
}

impl IncomeStatement {
    pub fn result(&self) -> f64 {
        self.total_income - self.total_expense
    }
}

/// What is had (assets) against where it comes from (equity, the result not
/// yet closed, debts). With every entry balanced, both sides are equal.
#[derive(Debug, Default)]
pub struct BalanceSheet {
    pub assets: Vec<(Account, f64)>,
    pub equity: Vec<(Account, f64)>,
    pub liabilities: Vec<(Account, f64)>,
    /// Income minus expenses since the first entry.
    pub result: f64,
    pub total_assets: f64,
    /// Equity accounts plus the result.
    pub total_equity: f64,
    pub total_liabilities: f64,
}

impl BalanceSheet {
    pub fn balanced(&self) -> bool {
        (self.total_assets - self.total_equity - self.total_liabilities).abs() < 0.01
    }
}

impl Book {
    /// Number of the other accounts (all of them when `except` is None).
    pub fn codes_except(&self, except: Option<&str>) -> Vec<&str> {
        self.accounts.iter().filter(|a| Some(a.id.as_str()) != except && !a.code.is_empty()).map(|a| a.code.as_str()).collect()
    }

    pub fn unnumbered(&self) -> usize {
        self.accounts.iter().filter(|a| a.code.is_empty()).count()
    }

    /// Gives every account without a number the next free one of its type.
    /// Returns how many were numbered.
    pub fn number_accounts(&mut self) -> usize {
        let mut used: Vec<String> = self.codes_except(None).into_iter().map(String::from).collect();
        let mut given: HashMap<String, String> = HashMap::new();
        for a in self.sorted_accounts() {
            if a.code.is_empty() {
                let refs: Vec<&str> = used.iter().map(String::as_str).collect();
                let c = suggest_code(a.kind, &refs);
                used.push(c.clone());
                given.insert(a.id.clone(), c);
            }
        }
        let at = crate::now_ms();
        for a in &mut self.accounts {
            if let Some(c) = given.get(&a.id) {
                a.code = c.clone();
                a.updated_at = at;
            }
        }
        given.len()
    }

    /// Debit-minus-credit per account over the entries with `from <= date <= to`.
    fn raw_sums(&self, from: &str, to: &str) -> HashMap<&str, f64> {
        let mut sums: HashMap<&str, f64> = HashMap::new();
        for e in self.entries.iter().filter(|e| e.date.as_str() >= from && e.date.as_str() <= to) {
            for l in &e.lines {
                *sums.entry(l.a.as_str()).or_default() += l.dr - l.cr;
            }
        }
        sums
    }

    fn rows(&self, sums: &HashMap<&str, f64>, kind: AccountType) -> Vec<(Account, f64)> {
        self.sorted_accounts()
            .into_iter()
            .filter(|a| a.kind == kind)
            .filter_map(|a| {
                let raw = *sums.get(a.id.as_str())?;
                (raw.abs() >= 0.005).then(|| (a.clone(), Book::normal_bal(a, raw)))
            })
            .collect()
    }

    /// Income and expenses per account between `from` and `to` (dates
    /// included), in account order.
    pub fn income_statement(&self, from: &str, to: &str) -> IncomeStatement {
        let sums = self.raw_sums(from, to);
        let income = self.rows(&sums, AccountType::Income);
        let expense = self.rows(&sums, AccountType::Expense);
        IncomeStatement {
            total_income: income.iter().map(|r| r.1).sum(),
            total_expense: expense.iter().map(|r| r.1).sum(),
            income,
            expense,
        }
    }

    /// Balance sheet at `to` (included).
    pub fn balance_sheet(&self, to: &str) -> BalanceSheet {
        let sums = self.raw_sums("", to);
        let mut result = 0.0;
        let mut orphan = 0.0; // lines of a deleted account still count
        for (id, v) in &sums {
            match self.type_of(id) {
                Some(AccountType::Income | AccountType::Expense) => result -= v,
                None => orphan += v,
                _ => {}
            }
        }
        let result = result - orphan;
        let assets = self.rows(&sums, AccountType::Asset);
        let equity = self.rows(&sums, AccountType::Equity);
        let liabilities = self.rows(&sums, AccountType::Liability);
        let sum = |r: &[(Account, f64)]| r.iter().map(|x| x.1).sum::<f64>();
        BalanceSheet {
            total_assets: sum(&assets),
            total_equity: sum(&equity) + result,
            total_liabilities: sum(&liabilities),
            result,
            assets,
            equity,
            liabilities,
        }
    }

    /// The journal as CSV, one row per line of an entry: UTF-8 with a BOM,
    /// CRLF line ends, "," and decimal dots (the desktop app is in English).
    pub fn journal_csv(&self) -> String {
        fn cell(v: &str) -> String {
            // A leading = + - @ would make a spreadsheet run the text.
            let v = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{v}") } else { v.to_string() };
            if v.contains([',', '"', '\n', '\r']) || v != v.trim() { format!("\"{}\"", v.replace('"', "\"\"")) } else { v }
        }
        let num = |v: f64| if v == 0.0 { String::new() } else { format!("{v:.2}") };
        // Books with currency accounts get the amount in the account's
        // currency and that currency as two more columns.
        let fx = self.has_foreign();
        let mut out = String::from("\u{feff}Date,Entry,Account number,Account,Type,Debit,Credit,Description");
        out.push_str(if fx { ",Amount in currency,Currency\r\n" } else { "\r\n" });
        for (i, e) in self.sorted_entries().into_iter().enumerate() {
            let mut lines: Vec<_> = e.lines.iter().collect();
            lines.sort_by(|a, b| b.dr.total_cmp(&a.dr)); // debits first
            for l in lines {
                let a = self.account(&l.a);
                let mut row = vec![
                    e.date.clone(),
                    (i + 1).to_string(),
                    cell(a.map_or("", |a| a.code.as_str())),
                    cell(&self.name_of(&l.a)),
                    cell(a.map_or("", |a| a.kind.label())),
                    num(l.dr),
                    num(l.cr),
                    cell(&e.memo),
                ];
                if fx {
                    let cur = a.map_or("", |a| a.cur.as_str());
                    match l.fx {
                        Some(v) if !cur.is_empty() => {
                            row.push(format!("{v:.*}", crate::decimals_of(cur) as usize));
                            row.push(cur.to_string());
                        }
                        _ => row.extend([String::new(), String::new()]),
                    }
                }
                out.push_str(&row.join(","));
                out.push_str("\r\n");
            }
        }
        out
    }

    /// Rows `journal_csv` writes (without the header).
    pub fn csv_rows(&self) -> usize {
        self.entries.iter().map(|e| e.lines.len()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Entry, Line, ym_shift};

    fn demo() -> Book {
        Book::seed("2026-11-27")
    }

    #[test]
    fn rules_of_the_chart_of_accounts() {
        use AccountType::*;
        for (c, k) in [("", Asset), ("512", Asset), ("6061", Expense), ("164", Liability), ("101", Equity), ("701", Income)] {
            assert_eq!(code_problem(c, k, &[]), None, "{c}");
        }
        for (c, k) in [("0", Asset), ("812", Asset), ("5a", Asset), ("123456789", Asset), ("601", Asset), ("512", Expense), ("512", Income), ("101", Asset), ("512", Equity)] {
            assert!(code_problem(c, k, &[]).is_some(), "{c} {k:?}");
        }
        assert!(code_problem("512", Asset, &["512"]).unwrap().contains("512"));
        assert_eq!(suggest_code(Expense, &[]), "601");
        assert_eq!(suggest_code(Expense, &["601", "602"]), "603");
        assert_eq!(suggest_code(Asset, &[]), "511");
    }

    #[test]
    fn class_comes_from_the_number_or_the_type() {
        let a = |kind, code: &str| Account { id: "x".into(), name: "x".into(), kind, budget: 0.0, updated_at: 0, code: code.into(), cur: String::new() };
        assert_eq!(a(AccountType::Asset, "213").class(), 2);
        assert_eq!(a(AccountType::Asset, "").class(), 5);
        assert_eq!(a(AccountType::Liability, "").class(), 1);
        assert_eq!(a(AccountType::Asset, "zz").class(), 5);
        assert_eq!(a(AccountType::Asset, "512").label(), "512 x");
    }

    #[test]
    fn demo_is_numbered_and_sorted_by_number() {
        let b = demo();
        assert_eq!(b.unnumbered(), 0);
        let assets: Vec<&str> = b.sorted_accounts().into_iter().filter(|a| a.kind == AccountType::Asset).map(|a| a.code.as_str()).collect();
        assert_eq!(assets, ["512", "5128", "517", "531"]);
    }

    #[test]
    fn numbering_the_others_gives_free_numbers_once() {
        let mut b = demo();
        b.save_account(None, "Fuel", AccountType::Expense, "", "").unwrap();
        b.save_account(None, "Gifts", AccountType::Expense, "", "").unwrap();
        b.save_account(None, "Car", AccountType::Asset, "", "").unwrap();
        assert!(b.save_account(None, "Bad", AccountType::Asset, "", "601").is_err());
        assert_eq!(b.unnumbered(), 3);
        assert_eq!(b.number_accounts(), 3);
        let mut codes = b.codes_except(None);
        let n = codes.len();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), n, "no duplicates");
        assert!(b.account("fuel").unwrap().code.starts_with('6'));
        assert_eq!(b.number_accounts(), 0);
    }

    #[test]
    fn an_older_app_never_takes_a_number_away() {
        let mine = demo();
        let mut old = mine.clone();
        for a in &mut old.accounts {
            a.code.clear();
            if a.id == "bank" {
                a.name = "My bank".into();
                a.updated_at = 5;
            }
        }
        let (m, r) = mine.merge(&old);
        let bank = m.account("bank").unwrap();
        assert_eq!((bank.name.as_str(), bank.code.as_str()), ("My bank", "512"));
        assert_eq!((r.accounts_updated, r.conflicts), (1, 0));
        // A newer number does travel.
        let mut renumbered = mine.clone();
        let bank = renumbered.accounts.iter_mut().find(|a| a.id == "bank").unwrap();
        bank.code = "5121".into();
        bank.updated_at = 9;
        let (m, r) = mine.merge(&renumbered);
        assert_eq!(m.account("bank").unwrap().code, "5121");
        assert_eq!(r.accounts_updated, 1);
    }

    #[test]
    fn number_travels_in_the_json() {
        let b = demo();
        let back = Book::from_json(&b.to_json()).unwrap();
        assert_eq!(back.account("bank").unwrap().code, "512");
        let old: Account = serde_json::from_str(r#"{"id":"cash","name":"Cash","type":"asset"}"#).unwrap();
        assert_eq!(old.code, "");
        assert!(!serde_json::to_string(&old).unwrap().contains("code"));
    }

    #[test]
    fn income_statement_is_the_months_income_and_expenses() {
        let b = demo();
        for off in [0, -1, -2] {
            let ym = ym_shift("2026-11", off);
            let r = b.income_statement(&format!("{ym}-01"), &format!("{ym}-31"));
            let t = b.totals(b.entries_in(&ym));
            assert!((r.total_income - t.inc).abs() < 1e-6 && (r.total_expense - t.exp).abs() < 1e-6, "{ym}");
        }
    }

    #[test]
    fn balance_sheet_balances_month_after_month() {
        let mut b = demo();
        for off in [-3, -2, -1, 0] {
            let ym = ym_shift("2026-11", off);
            let s = b.balance_sheet(&format!("{ym}-31"));
            assert!(s.balanced(), "{ym}");
            let to = format!("{ym}-31");
            let t = b.totals(b.entries.iter().filter(|e| e.date <= to));
            assert!((s.result - (t.inc - t.exp)).abs() < 1e-6, "{ym}");
        }
        assert_eq!(b.balance_sheet("9999").liabilities[0].0.id, "loan");
        // Still balanced when an account in use is gone (a merge can do it).
        b.accounts.retain(|a| a.id != "food");
        assert!(b.balance_sheet("9999").balanced());
    }

    #[test]
    fn csv_has_one_row_per_line_and_quotes_what_it_must() {
        let mut b = demo();
        b.entries.push(Entry {
            id: "e1".into(),
            date: "2026-11-20".into(),
            memo: "Lunch, \"chez Ali\"".into(),
            lines: vec![Line { a: "eating".into(), dr: 1250.5, cr: 0.0, fx: None }, Line { a: "cash".into(), dr: 0.0, cr: 1250.5, fx: None }],
        });
        let csv = b.journal_csv();
        assert!(csv.starts_with('\u{feff}'));
        let rows: Vec<&str> = csv[3..].trim_end().split("\r\n").collect();
        assert_eq!(rows.len(), b.csv_rows() + 1);
        let ali: Vec<&&str> = rows.iter().filter(|r| r.contains("chez Ali")).collect();
        assert_eq!(ali.len(), 2);
        assert!(ali[0].contains(r#""Lunch, ""chez Ali""""#));
        assert!(ali[0].contains(",625,") && ali[0].contains("1250.50"));
    }
}
