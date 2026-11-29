# Accounts and budgets — code walkthrough

[← All features](../README.md) · [How it works](FUNCTIONALITY.md)

- `AccountForm` (`ui/app.slint`), `Book::save_account(id, name, kind, budget, code)`, `Book::delete_account`.
- Numbers: `ledger-core/src/chart.rs` — `Account::class`, `code_problem`, `suggest_code`, `by_code`, `Book::number_accounts`. Same rules as `lib/model.dart` on Android.
- `on_af_type_changed` (main.rs) replaces the proposed number when the type changes, unless the user typed one.
- Every change is stamped (`updated_at`): on merge, the most recent wins; an incoming version without a number keeps the local one.
- Deleting leaves a tombstone.
