# Gap 0014: `CashFlowSchedule` Lacks Dynamic Basket-Lot Sizing, Extended Period Cadences, and Separate SIP Horizon

- **Severity**: medium
- **Status**: open
- **Area**: `src/cashflow.rs`
- **Consumers**: `tantra-ledger` (gap `0027`), `tantra-runtime` (gaps `0044`, `0056`), `tantra-strategies` (gap `0021`), `tantra-ui-web` (gap `0093`)

## Done (SCHEMA_VERSION 18)

`ContributionSizing { FixedAmount, BasketLots { lots } }` (legacy `periodic_amount` payloads parse/serialize unchanged); cadences `EveryNWeeks`, `EveryNMonths { months, day }`, `EveryNDays`; optional `max_installments`, `contribution_end_date`, `rebalance_after_sip`; `expand_lots(calendar, basket_cost)`; `cash_injecting_installments()`. Tests: `tests/cashflow_tests.rs`, golden `tests/golden/cashflow_lot_sip.json`.

## Remaining

1. Consumers migrate: `periodic_amount()` now returns `Option<Money>`, `total_contributed()` errors for basket-lot schedules, and `CashFlowScheduleParts` literals need the new fields (`tantra-ledger` 0027, `tantra-runtime` 0044/0056, `tantra-strategies` 0021, `tantra-ui-web` 0093).
2. Close this gap once the consumers land.
