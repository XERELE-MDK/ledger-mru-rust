# Currencies — code walkthrough

[← All features](../README.md) · [How it works](FUNCTIONALITY.md)

## ledger-core

| Where | What |
|---|---|
| `lib.rs` | `Account.cur` (`""` = MRU), `Line.fx: Option<f64>` (serde: skipped when empty), `Line::fx_raw`, validation in `from_json`, merge rules |
| `lib.rs` | `NewEntry.rate` / `.other`, `entry_currencies`, `entry_mru`, `fx_for`: the entry form's currency logic, as in the Android form |
| `fx.rs` | `CURRENCIES`, `decimals_of`, `round_cur`, `fmt_cur`, `fmt_rate`, `Rates`, `rate_urls`, `rates_from_er_api` / `rates_from_cdn`, `Book::fx_raw_bal`, `revaluation`, `revalue`, `set_currency`, `same_but_fx` |
| `chart.rs` | `journal_csv`: two more columns when the book has a currency account |

No network in the core: the app downloads, the core parses. 8 tests in `fx.rs`.

Revaluation: `diff = round2(round2(fx_raw_bal × rate) − raw_bal)`; `diff > 0` → Dr account / Cr 766, else Dr 666 / Cr account.

Merge with versions before 1.4: an account without `cur` keeps the local one; an entry that only lost its `fx` (`same_but_fx`) is not a conflict.

## ledger-desktop

- `download_rates`: `ureq` with rustls (`ring` provider, no C toolchain needed), 15 s timeout, sources from `rate_urls` in order.
- `fetch_rates_bg`: downloads on a thread; a 150 ms timer on the UI thread picks up the result, saves `ledger.rates.json` and refreshes.
- `update_preview`: fills the rate and the second amount from the known rates until the user types in them (`rate_typed`, `other_typed`), and shows `10.00 € = 438.8 MRU`.
- `refresh_revalue` feeds the `RevalueForm` overlay (`overlay == 5`); `refresh` feeds the rates card (`rate-rows`) and the currency balance of each account (`AcctRow.fx`).
- The screenshot scenario creates a euro account, records 10 € of groceries, revalues at 44 and checks every amount (`21_*` to `24_*`).
- `net_tests::downloads_todays_rates` checks the real sources; it needs the Internet, so it only runs with `cargo test -- --ignored`.
