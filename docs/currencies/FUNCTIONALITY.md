# Currencies — how it works

[← All features](../README.md) · [Code walkthrough](CODE_WALKTHROUGH.md)

Same rules as the Android app ([full description](https://github.com/XERELE-MDK/ledger-mru-flutter/blob/main/docs/currencies/FUNCTIONALITY.md)). The book stays in **MRU**; an asset or a debt can be held in **EUR, USD or JPY**.

## Where

| What | Where in the desktop app |
|---|---|
| Currency of an account | *Accounts → the account → Currency* (assets and liabilities; fixed once the account has entries) |
| Entry in a currency | *New entry*: the amount is typed in the account's currency, with a **Rate** field and **Get the rate** |
| Between two currencies | a **Received (USD)** field for the second amount |
| Exchange rates | *Accounts → Exchange rates*: one line per currency, type a rate and press Enter, or **Update rates** |
| Revaluation | *Accounts → Revalue currency accounts*: book value, value at today's rate, gain or loss, **Record** |
| Balances | the account list shows the MRU balance and the currency balance below it |

## Rates

A rate is MRU for one unit (1 € = 43.88 MRU). Downloaded from open.er-api.com, then currency-api (jsDelivr, then its Cloudflare mirror) for a past date. They are kept in `ledger.rates.json` next to `ledger.json`, never in the ledger file.

Only the public rate lists are downloaded: nothing about your accounts leaves the computer.

## Revaluation

The difference between the currency balance at today's rate and the MRU value in the book goes to **Exchange gains** (766) or **Exchange losses** (666), created when missing.

## Compatibility

The file gets two optional keys (`cur` on an account, `fx` on a line). A version before 1.4 opens it and ignores them; a merge never lets it remove them. Update every device to 1.4 anyway.
