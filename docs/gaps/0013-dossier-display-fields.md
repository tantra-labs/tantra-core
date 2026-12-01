# 0013 — `ResearchDossier` lacks fields the Research tab dossier views need

**Status**: open
**Area**: `src/dossier.rs` (`PortfolioImpactDelta`, `CandidateTradeSpec`, `CashFlowProjectionSummary`, `OptionsCapitalCheck`)
**Consumer**: `tantra-ui-web` gap 0088 (design 0003 §2.2–2.3)

## What's missing

The v12 dossier carries summary numbers only. The web dossier views render what is there and
show "not in dossier" for the rest:

1. `PortfolioImpactDelta` has sector weights but no per-instrument weights before/after, so the
   before/after card cannot draw per-symbol allocation bars.
2. `CandidateTradeSpec` has no per-candidate `ValidationBlock` (only the receipt has one) and no
   marginal (Euler) risk contribution.
3. `CashFlowProjectionSummary` has no per-period path: no contributed-vs-value series, no
   bootstrap percentile bands, no TWRR, no benchmark, no carry-forward residual cash, no sleeve
   weights per period.
4. `OptionsCapitalCheck` has `required_premium_or_margin` but no lot size, lot cost, or
   SPAN/exposure split with spread hedge benefit.

## Why

Plan 0007 froze the v12 dossier around verification and gating, not display.

## How to close it

Add optional fields (`#[serde(default)]`, so v12 dossiers still parse) in a v13 schema:
`instrument_weights_before/after`, `CandidateTradeSpec::{validation, marginal_risk_contribution}`,
`CashFlowProjectionSummary::path: Vec<ProjectionPoint { date_ist, contributed, value_p10,
value_p50, value_p90, residual_cash }>` plus `twrr` and `benchmark_xirr`, and
`OptionsCapitalCheck::{lot_size, lot_cost, span_margin, exposure_margin}`. Freeze goldens, then
have the agent producers fill them and drop the web placeholders.
