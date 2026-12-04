# Gap 0014: `CashFlowSchedule` Lacks Dynamic Basket-Lot Sizing, Extended Period Cadences, and Separate SIP Horizon

- **Severity**: medium
- **Status**: open
- **Area**: `src/cashflow.rs`
- **Consumers**: `tantra-ledger` (gap `0027`), `tantra-runtime` (gaps `0044`, `0056`), `tantra-strategies` (gap `0021`), `tantra-ui-web` (gap `0093`)

## Problem

`tantra_core::CashFlowSchedule` (`src/cashflow.rs`) models recurring SIP inflows strictly as:
1. A fixed monetary amount (`periodic_amount: Money`), and
2. Four fixed `ContributionCadence` variants (`Weekly`, `BiWeekly`, `MonthlyIstDay { day }`, `Quarterly`).

This contract cannot represent the dynamic lot-sized SIP and rebalance schedules exercised by `tantra-examples/examples/universes/10_alpha30_lot_sip_backtest.py`:
- **Dynamic basket-lot installment sizing (`--lots K`)**: Each SIP installment injects `K * sum(active_basket_prices)` on the rebalance date rather than a fixed rupee amount, scaling naturally with whole-share basket cost.
- **Extended period specs (`--sip-period`)**: `'3w'` (21-day), `'2m'` (bi-monthly), and arbitrary `'Nd'` calendar-day cadences rolled forward onto trading sessions.
- **Installment & SIP-window caps (`--no-of-sip`, `--sip-duration`)**: Capping cash injections after `N` installments or `D` days while allowing the backtest/rebalance schedule to continue cashlessly (`rebalance_after_sip = true`, `lots = 0`) through `end_date`.

## Required Changes

1. Introduce a `ContributionSizing` sum type on `CashFlowSchedule` (or a sibling `LotSipSchedule` wire contract with `JsonSchema` + `deny_unknown_fields`):
   - `FixedAmount(Money)` (preserving backward compatibility where possible or bumping `SCHEMA_VERSION` cleanly)
   - `BasketLots { lots: u32 }` (evaluated against active universe prices at each scheduled session; `lots == 0` represents cashless rebalance)
2. Extend `ContributionCadence` to cover `EveryNWeeks { weeks: u8 }`, `EveryNMonths { months: u8, day: u8 }`, and `EveryNDays { days: u16 }` with validated constructors (`>= 1`).
3. Add optional `max_installments: Option<u32>` and `contribution_end_date: Option<NaiveDate>` fields distinct from the overall simulation `end_date`, plus `rebalance_after_sip: bool`.
4. Add unit + `proptest` + golden schema coverage in `tests/cashflow_tests.rs`.
