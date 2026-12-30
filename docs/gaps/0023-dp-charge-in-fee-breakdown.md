# Gap 0023 — DP charge missing from `FeeBreakdown` and `IndiaFeeSchedule`

- **Status**: partially closed (2026-12-30)
- **Plan**: root [`0036`](../../../docs/plans/0036-portfolio-fees-and-fy-capital-gains.md), scheduled in root `0027` step 50
- **Target Scope**: `tantra-runtime` (`/fees/estimate`, rebalance leg fees), `tantra-ui-web`

## Done

- `FeeBreakdown.dp_charges` (DP incl. its GST; serde default zero; in `total()`), schema v28 (`3c1e093`).
- `IndiaFeeSchedule` charges DP (default ₹13.50 + 18% GST = ₹15.93, `with_dp_charge`) on delivery sells, and `estimate_batch_fees` charges it once per instrument per batch (tantra-market `55222e3`).

## Remaining

1. Runtime `/fees/estimate` and rebalance leg fees call `estimate_batch_fees` for same-day legs; runtime backtest/summary fee structs carry `dp_charges`; regenerate OpenAPI and clients (runtime plan 0020 / gap 0078).
2. Add the DP column to the UI fee breakdown and CSVs (`tantra-ui-web`).
