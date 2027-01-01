# 0026 — Kernel contracts for `FreshnessPolicy`, `CapitalDeploymentPolicy` dip triggers, `ExtensionManifest` / `ArtifactBlock`, `CredentialVault`, and `PortfolioImportPreview`

**Status**: open (2027-01-01)  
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
