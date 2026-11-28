# 0011 — Missing `ResearchDossier`, `VerificationReceipt`, and `PortfolioImpactDelta` wire contracts

**Status**: open
**Severity**: high
**Plan**: [`0007`](../plans/0007-verifiable-research-dossier-cashflow-and-suitability-contracts.md) (root [`0024`](../../../docs/plans/0024-autonomous-portfolio-aware-verifiable-research-platform.md))

## What's missing

`tantra-core` provides `TradePlan` (`src/trade_plan.rs`), `Decision` (`src/decision.rs`), and `ValidationBlock` (`src/analytics.rs`), **but has no canonical wire schema for an agent-produced verifiable research dossier** (`ResearchDossier`), its cryptographic/runtime provenance bundle (`VerificationReceipt`), or its portfolio before/after diversification delta (`PortfolioImpactDelta`).

## Why

Without a closed (`#[serde(deny_unknown_fields)]`), `JsonSchema`-derived `ResearchDossier` contract in L0:
1. Agents emit free-form markdown prose where numeric claims (Sharpe, fee drag, lot cost, XIRR, sector weights) cannot be mechanically cross-checked against `RunStore`, `DataReferenceStore`, or Lakehouse v3 commit SHAs.
2. External MCP clients (Claude/Gemini) and in-process ACP sessions have no shared DTO to persist in `tantra-runtime` or render into the `tantra-ui-web` / `tantra-tui` **Research** tab.

## How to close it

1. Add `src/dossier.rs` (pure `Decimal`/`Money`, zero I/O, zero wall-clock, `wasm32-unknown-unknown` clean) defining `DossierId`, `UseCaseKind`, `VerificationReceipt`, `VerificationStatus`, `PortfolioImpactDelta`, `AccumulationFlag`, `PayoffCurveSpec`, `CashFlowProjectionSummary`, `CandidateTradeSpec`, and `ResearchDossier`.
2. Export in `src/lib.rs`, register in `src/schema.rs` (`domain_schema()`), bump `SCHEMA_VERSION` with recursive compatibility gate coverage, and add unit + `proptest` + golden JSON round-trip tests in `tests/dossier_schema_tests.rs`.
