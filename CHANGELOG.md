# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) · numbers: [SemVer](https://semver.org/).
The three repositories ([rust](https://github.com/XERELE-MDK/ledger-mru-rust), [flutter](https://github.com/XERELE-MDK/ledger-mru-flutter), [mobile](https://github.com/XERELE-MDK/ledger-mru-mobile)) move forward with **the same number**.

> Git history starts at **1.1.3**. Earlier versions are listed for the record: their code was not kept, so they have no tag and no downloads.

## [Unreleased]

## [1.4.0] — 2026-12-19

> 1.3.0 was never published: its changes ship here, with the currencies.

### Added
- **Currencies** (EUR, USD, JPY), same rules and JSON keys as the Android app: currency field on accounts, rate and "Get the rate" in the entry form, Exchange rates card, Revalue panel ([doc](docs/currencies/FUNCTIONALITY.md)). Rates are downloaded with `ureq` + rustls and kept in `ledger.rates.json`.
- **Income statement** and **balance sheet** in Reports, side by side ([doc](docs/screens/FUNCTIONALITY.md)).
- **Account numbers** in classes 1–7 (same rules and JSON key `code` as the Android app), accounts grouped by class in Accountant mode ([doc](docs/accounts-and-budgets/FUNCTIONALITY.md)).
- **Export CSV** of the journal ([doc](docs/import-export/FUNCTIONALITY.md)).
- **About** card in Accounts.
- Company: **Gamunitz**, shown in About.
- New **logo** (window and Linux package icon), made in ledger-mru-flutter `branding/`.
- `tools/bench_desktop.py`: start-up time and memory of the desktop apps.
### Changed
- The app is now called **Daftar** (ledger, notebook in Arabic / Hassaniya) instead of Ledger MRU, since it is no longer MRU only. Repositories, file names and package ids are unchanged.
- Trial balance grouped with subtotals; shaded rows.
- Documentation and README are now in English.

## [1.2.0] — 2026-11-25

### Added
- **Opening balances**: what you own and owe on day one, as one balanced entry ([doc](docs/opening-balances/FUNCTIONALITY.md)).
- Per-feature documentation, automated builds, GPL-3.0 licence.
### Fixed
- `1,250` is read as 1250, not 1.25: same rules as Flutter, on shared test cases.

## [1.1.3] — 2026-11-25

### Added
- "Start with an empty book": removes the demo, and nothing else.
### Fixed
- Two demos in two languages no longer conflict.

## 1.1.2 — 2026-11-25

### Fixed
- Sync loop: an identical file is no longer rewritten.
- A file that arrived late, but older than the others, went unnoticed.
- Undoing a deletion that was already synced did not hold.
- "Reset" and "Replace" are refused while sync is on.

## 1.1.1 — 2026-11-25

### Fixed
- An infinite amount (`inf`, `1e400`) made the book unreadable.
- An unreadable book is set aside, untouched; sync is disconnected.

## 1.1.0 — 2026-11-24

### Added
- New icon, Linux packages, glibc 2.34 compatibility.

[1.4.0]: https://github.com/XERELE-MDK/ledger-mru-rust/releases/tag/v1.4.0
[1.2.0]: https://github.com/XERELE-MDK/ledger-mru-rust/releases/tag/v1.2.0
[1.1.3]: https://github.com/XERELE-MDK/ledger-mru-rust/releases/tag/v1.1.3
