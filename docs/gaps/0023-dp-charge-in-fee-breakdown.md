# Gap 0023 — DP charge missing from `FeeBreakdown` and `IndiaFeeSchedule`

- **Status**: Open (2026-12-30)
- **Plan**: root [`0036`](../../../docs/plans/0036-portfolio-fees-and-fy-capital-gains.md)
- **Target Scope**: `tantra-core`, `tantra-runtime` (`/fees/estimate`, rebalance leg fees), `tantra-ui-web`

## Problem

Indian delivery sells pay a depository participant (DP) charge: a flat amount per
ISIN per sell day (typically ₹13.50 + 18% GST at discount brokers). `FeeBreakdown`
has no field for it and `IndiaFeeSchedule` never charges it, so recorded fees,
rebalance fee estimates and capital-gains charges understate every sell by about ₹16.

It is not a per-order percentage: two sells of the same stock on one day pay it once,
so it cannot be folded into an existing per-leg field.

## Required Changes

1. Add `dp_charges: Money` to `FeeBreakdown` (serde default zero for stored documents) and
   include it in `total()`.
2. Give `IndiaFeeSchedule` a configurable DP charge and GST on it; charge it on a delivery
   sell leg, with a way for batch callers (rebalance, `/fees/estimate`) to charge it once
   per instrument per day.
3. Regenerate the runtime OpenAPI and clients; add the column to the UI's fee breakdown and
   CSVs.

## Verification

Golden vector for one delivery sell (DP + GST), and a batch of two same-day sells of one
ISIN charging DP once.
