# 0012 — Missing `CashFlowSchedule`, `OptionsCapitalCheck`, and `FeeSchedulePort` primitives

**Status**: open
**Severity**: high
**Plan**: [`0007`](../plans/0007-verifiable-research-dossier-cashflow-and-suitability-contracts.md) (root [`0024`](../../../docs/plans/0024-autonomous-portfolio-aware-verifiable-research-platform.md))

## What's missing or duplicated

1. **No `CashFlowSchedule` VO**: `tantra-core` has no representation of recurring periodic savings/contributions (e.g., `₹10,000/month × 24 months` on IST trading sessions) required by multi-period cash-flow optimization, SIP backtesting, and `XIRR`.
2. **No `OptionsCapitalCheck` / `SuitabilityVerdict` VO**: `src/sizing.rs` and `src/trade_plan.rs` model equity stop-distance sizing, not small-capital F&O feasibility (`lot_size × ask <= capital`, SPAN+exposure margin, round-trip statutory + flat brokerage fee drag bps, theta/day, break-even vs `1σ` IV move).
3. **Missing `FeeSchedulePort` in `src/ports.rs` (causes 4× statutory fee duplication)**: Because `tantra-core::ports` lacks a pure `FeeSchedulePort` returning a canonical `FeeBreakdown`, downstream crates (`tantra-agent-chat-tools/src/calc.rs`, `tantra-ui-core`, `tantra-ui-web/src/lib/indian-charges.ts`) each re-hardcode Indian STT/GST/stamp-duty formulas alongside canonical `tantra-market-finance::india::costs`.

## Why

L0 originally modeled single-shot orders and equity `PositionSizeRequest` without multi-period cash inflows or venue fee ports.

## How to close it

1. Add `CashFlowSchedule`, `ContributionCadence`, and `CashFlowEvent` in `src/cashflow.rs` with validated `try_new` invariants (`installments >= 1`, `periodic_amount > 0`, currency match with `initial_capital`) and trading-day expansion over `&dyn TradingCalendar`.
2. Add `OptionsCapitalCheck`, `SuitabilityVerdict`, and `SuitabilityReason` in `src/options_suitability.rs`.
3. Add `FeeBreakdown` and `FeeSchedulePort` in `src/ports.rs` so L1/L3/L5 consumers depend only on L0 while L2 `tantra-market-finance` provides the single implementation.
4. Cover with `tests/cashflow_tests.rs`, `tests/options_suitability_tests.rs`, and `proptest` invariants.
