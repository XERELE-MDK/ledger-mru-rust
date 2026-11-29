# Accounts and budgets — how it works

[← All features](../README.md) · [Code walkthrough](CODE_WALKTHROUGH.md)

*Accounts* lists the accounts by type (by class in Accountant mode). An expense account can carry a monthly budget. An account in use cannot be deleted.

## Account numbers *(1.3)*

An account can have an optional **number** from the French / Mauritanian chart of accounts; its first digit is the class: 1 capital and long-term debts, 2 fixed assets, 3 stocks, 4 third parties, 5 cash and bank, 6 expenses, 7 income.

- The number must fit the type (an expense in 6, income in 7, an asset in 2–5, a liability in 1, 4 or 5, equity in 1) and be unique.
- In Accountant mode a new account is offered the next free number (`601`, `602`…), and *Number the accounts without a number* numbers the rest at once.
- Older versions ignore the number, and a merge never lets them remove it.

Full table and examples: [Android documentation](https://github.com/XERELE-MDK/ledger-mru-flutter/blob/main/docs/accounts-and-budgets/FUNCTIONALITY.md#account-numbers-and-classes).
