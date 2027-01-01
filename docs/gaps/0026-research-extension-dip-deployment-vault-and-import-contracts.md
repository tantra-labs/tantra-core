# 0026 — Kernel contracts for `FreshnessPolicy`, `CapitalDeploymentPolicy` dip triggers, `ExtensionManifest` / `ArtifactBlock`, `CredentialVault`, and `PortfolioImportPreview`

**Status**: partially closed (2027-01-01; items 1-2 done, schema v31)  
**Plan**: root [`0038`](../../../docs/plans/0038-research-workbench-dynamic-ui-and-broker-bridge.md)

## What's stubbed or hardcoded

1. **No freshness or session-lag contract**: `tantra-core` has `Provenance` (`gap 0025`), but no `FreshnessPolicy` (`RequireLatestSession { max_lag_sessions }` | `AllowStale { max_lag_sessions }`) or `MarkTimestamp { as_of, session_lag_days, provenance }` value objects to fail-close stale rebalance/valuation pricing.
2. **No market-down / dip-deployment grammar**: Capital inflows have only raw `CashFlowEvent`; there are no canonical `Decimal`-only types for `CapitalDeploymentPolicy`, `DipTriggerSpec` (`BenchmarkDrawdownPct`, `UniverseDrawdownPct`, `VixLevel`, `RsiBelow`, `BelowSmaPct`), `DryPowderReserve`, or cooldown/monthly budget caps.
3. **No dynamic extension or artifact block schema**: No canonical `ExtensionManifest` (`ExtensionKind::{Screener, Study, Allocator, DeploymentPolicy, Strategy}`, `ParamFieldSpec`) or `ArtifactBlock` (`DataGridBlock`, `ChartOverlayBlock`, `MetricStripBlock`, `ActionProposalBlock` / `OrderBasketProposal`) wire contracts exist in L0 for schema-driven L5 UI rendering.
4. **No `BrokerCredentialSchema`, `CredentialVault` port, or `PortfolioImportPreview` DTOs**: Broker credentials lack a schema descriptor VO and zero-I/O `CredentialVault` port trait, and external holdings/tax-lot import lacks canonical `ImportedHoldingRow`, `ImportedTaxLot`, and `PortfolioImportPreview` DTOs.

## Why

L3/L5 evolved fixed REST handlers and hardcoded frontend forms before Tantra's research-first dynamic workbench and open broker onboarding architecture (`root plan 0038`) was specified.

## How to close it

1. Add zero-I/O, zero-clock, `Decimal`-only value objects, DTOs (`schemars::JsonSchema`), and port traits in `tantra-core` for:
   - `FreshnessPolicy` and `MarkFreshness`;
   - `CapitalDeploymentPolicy`, `DipTriggerSpec`, `DipMetric`, and `WeightingModelSpec`;
   - `ExtensionManifest`, `ExtensionKind`, `ParamFieldSpec`, `ArtifactBlock`, and `OrderBasketProposal`;
   - `BrokerCredentialSchema`, `CredentialFieldSpec`, `MaskedCredentialStatus`, and `CredentialVault` trait (`SecretString` inputs, zero raw secret getters on list/status);
   - `PortfolioImportSource` (`BrokerApi`, `CasStatement`, `BrokerCsv`), `ImportedHoldingRow`, `ImportedTaxLot`, and `PortfolioImportPreview`.
2. Add property and serde/schema golden tests under `crates/tantra-core/tests/` (zero inline `#[test]`, `--profile prod`).

## Progress

- **Items 1-2 done (2027-01-01, schema v31, Wave R1)**: `src/freshness.rs`: `FreshnessPolicy` (`mode`: `require_latest_session {max_lag_sessions}` default 0 | `allow_stale {max_lag_sessions?}`), `MarkFreshness`, `FreshnessReport` (`lagging` sorted, `Unavailable` quality always lags), `trading_sessions_between` (saturates at `u32::MAX` past 3660 days). `src/deployment.rs`: `DipMetric` (7 kinds, zero period/lookback refused), `TriggerDirection`, `TrancheSize`, `DipTriggerSpec` (`is_breached` inclusive), `BaseContribution`, `DryPowderReserve`, `DeploymentBudget`, `CapitalDeploymentPolicy` (`mode()`: calendar_sip/dip_triggered/hybrid; at most 16 tiers; benchmark required by benchmark metrics; one currency), `WeightingModelSpec` (`equal_weight_lot_pool`, `index_constituent_weight`, `factor_rank_top_n`, `target_weights` summing exactly 100). Every value object validates on deserialize. Tests: `tests/freshness_policy_tests.rs`, `tests/capital_deployment_tests.rs`. The user-Python `allocator` weighting variant waits for item 3 (Wave R3).
- **Open**: items 3 (extension manifest / artifact blocks, Wave R3) and 4 (credential schema / vault port / import DTOs, Wave R2).
