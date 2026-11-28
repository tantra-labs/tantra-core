# Plan 0007: Verifiable Research Dossier, Cash-Flow Schedule & Suitability Wire Contracts

**Status**: Proposed (Planning-Only — No Code Landed)
**Date**: 2026-11-28
**Target Scope**: `tantra-core` (`src/dossier.rs`, `src/cashflow.rs`, `src/options_suitability.rs`, `src/ports.rs`, `src/schema.rs`)
**Master Plan**: [`docs/plans/0024-autonomous-portfolio-aware-verifiable-research-platform.md`](../../../docs/plans/0024-autonomous-portfolio-aware-verifiable-research-platform.md) · Design [`docs/design/0007`](../../../docs/design/0007-autonomous-verifiable-portfolio-aware-research-and-ui.md)

## 0. Executive Summary & Objective

Define the canonical Tier-L0 value objects, closed-schema wire DTOs (`#[serde(deny_unknown_fields)]`, `JsonSchema`), and pure port traits needed across L1–L6 to support autonomous, verifiable, portfolio-aware research for lump-sum capital deployment (`₹1,00,000`), small-capital options suitability (`₹10,000`), and recurring monthly cash-flow plans (`₹10,000/mo × 24m`).

## 1. Context & Gaps Covered

- [`docs/gaps/0011-research-dossier-and-verification-receipt-contracts.md`](../gaps/0011-research-dossier-and-verification-receipt-contracts.md) — Canonical `ResearchDossier`, `VerificationReceipt`, `PortfolioImpactDelta`, `CandidateTradeSpec`, `PayoffCurveSpec`, and `SuitabilityVerdict` wire contracts.
- [`docs/gaps/0012-cashflow-schedule-and-options-feasibility-types.md`](../gaps/0012-cashflow-schedule-and-options-feasibility-types.md) — `CashFlowSchedule` (`PeriodicContribution`), `OptionsCapitalCheck`, and `FeeSchedulePort` trait in `src/ports.rs` (eliminating 4× statutory fee duplication downstream).

## 2. Component Specifications & Phases

### Phase A — Cash-Flow, Fee Port & Options Feasibility Primitives (`gap 0012`)
1. `src/cashflow.rs`:
   - `ContributionCadence::{Weekly, BiWeekly, MonthlyIstDay(u8), Quarterly}` with validated day bounds (`1..=28`).
   - `CashFlowEvent { date_ist: NaiveDate, amount: Money }` and `CashFlowSchedule` (`initial_capital: Money`, `periodic_amount: Money`, `cadence`, `installments: u16`, `start_date_ist: NaiveDate`) with pure deterministic expansion (`expand_dates(&dyn TradingCalendar)` rolling non-trading days forward to the next open session).
2. `src/options_suitability.rs`:
   - `OptionsCapitalCheck` (`available_capital: Money`, `required_premium_or_margin: Money`, `round_trip_fees: Money`, `fee_drag_bps: Decimal`, `max_loss: Money`, `max_loss_pct_of_capital: Decimal`, `breakeven_move_pct: Decimal`, `iv_expected_move_1sigma_pct: Decimal`, `theta_per_day: Money`, `verdict: SuitabilityVerdict`).
   - `SuitabilityVerdict::{Suitable, Conditional { warnings: Vec<SuitabilityReason> }, Refused { reasons: Vec<SuitabilityReason> }}`.
3. `src/ports.rs`:
   - Add `FeeSchedulePort` (`estimate_order_fees`, `estimate_round_trip_fees` returning exact-`Decimal` `FeeBreakdown` in `Money` without `f64`).

### Phase B — `ResearchDossier` & `VerificationReceipt` Wire Schema (`gap 0011`)
1. `src/dossier.rs`:
   - `DossierId` (UUIDv7/v4 newtype), `UseCaseKind::{CapitalDeployment, OptionsSuitability, RecurringSavingsPlan, CustomResearch}`.
   - `VerificationReceipt`: `receipt_id`, `lakehouse_commit_sha: Option<String>`, `as_of_ist: String`, `backtest_run_ids: Vec<String>`, `data_ref_ids: Vec<String>`, `decision_audit_hashes: Vec<String>`, `fee_schedule_id: String`, `validation_block: Option<ValidationBlock>`, `status: VerificationStatus::{Verified, PartialUnavailable, UnverifiedRejected}`.
   - `PortfolioImpactDelta`: before/after `total_equity: Money`, `hhi_before`/`hhi_after: Decimal`, `effective_n_before`/`effective_n_after: Decimal`, `max_single_weight_before`/`after`, `sector_weights_before`/`after`, `marginal_correlations`, `single_point_accumulation_flags: Vec<AccumulationFlag>`.
   - `ResearchDossier`: closed-schema aggregate combining `UseCaseKind`, `PortfolioImpactDelta`, `Option<OptionsCapitalCheck>`, `Option<CashFlowProjectionSummary>`, `Vec<CandidateTradeSpec>` (wrapping `TradePlan`), and mandatory `VerificationReceipt`.
2. `src/schema.rs`:
   - Register all new wire types in `domain_schema()`, bump `SCHEMA_VERSION` (`v11 -> v12`), freeze compatibility snapshot, add `proptest` + golden JSON vectors in `tests/dossier_schema_tests.rs` and `tests/cashflow_tests.rs`, and verify `cargo check --target wasm32-unknown-unknown --profile prod`.
