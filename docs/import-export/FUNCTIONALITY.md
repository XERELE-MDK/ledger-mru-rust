# Import and export — how it works

[← All features](../README.md) · [Code walkthrough](CODE_WALKTHROUGH.md)

*Accounts → Data*: the path is typed.

- **Merge** keeps both sides, deletions included.
- **Replace** takes the file as it is; refused while sync is on.

Undo is offered. Known limit: undoing a merge does not hold while sync is on.

## CSV *(1.3)*

**Export CSV** writes the journal next to the path above, with the same name and `.csv`: one row per line of an entry (date, entry number, account number, account, type, debit, credit, description). UTF-8 with a BOM, `,` separators and decimal dots; a cell starting with `=`, `+`, `-` or `@` gets a leading `'` so spreadsheets never run it. Export only.
