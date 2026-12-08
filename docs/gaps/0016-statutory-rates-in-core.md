# Gap 0016: Pure Statutory Rate Tables Lived in `tantra-ledger`

- **Severity**: low
- **Status**: done in core (no schema bump); consumer migration pending
- **Area**: `src/india_charges/{segments,statutory}.rs`
- **Consumers**: `tantra-ledger` (re-exports), `tantra-market-finance` (to drop its `tantra-ledger` dependency)
- **Plan**: root plan 0026 Phase 0.3 (§3.2 defect 2)

## Done

Moved the pure `Decimal` per-segment exchange turnover fee tables (`SegmentProduct`, `exchange_turnover_charge`, `turnover_fee_rate`, ...) and MCX/CDS/SEBI statutory rates into `tantra-core` as `tantra_core::{segments, statutory}` (module `india_charges`). Plain functions/enum, no wire types, no `JsonSchema`, no new deps. `tantra-ledger::journal::{segments,statutory}` now re-export them, so existing paths are preserved. Tests: `tests/india_charges_tests.rs`.

## Remaining

1. `tantra-market-finance` switches to `tantra_core::{segments, statutory}` and drops its `tantra-ledger` dependency (plan 0026 Phase 0.3 step 2).
