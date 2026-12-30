# Gap 0025 — `BrokerSymbolRef` token cross-reference, `Provenance` wire metadata, and unified `InstrumentKind`/`CorporateAction`

- **Status**: open (2026-12-30)
- **Plan**: [`0010`](../plans/0010-canonical-kernel-order-instrument-and-port-contracts.md) (root [`0037`](../../../docs/plans/0037-systematic-categorized-api-architecture.md), root gap [`0035`](../../../docs/gaps/0035-openapi-v2-anyvalue-and-wire-id-fragmentation.md))
- **Target Scope**: `tantra-core/src/{instrument,types,wire,ports}.rs`

## What's stubbed or hardcoded

1. `Instrument` (`src/instrument.rs:88-115`) carries no cross-broker identifier descriptor (`BrokerSymbolRef`) or MCX unit/contract mode (`LotUnitMode`) or `quotation_multiplier: Decimal`, forcing downstream crates to maintain incompatible single-token strings that break on Dhan's 8,642 `NFO` (`D`) vs `NCO` (`M`) `securityId` collisions and Zerodha's contract-denominated MCX quantities.
2. `InstrumentKind` in `tantra-core` (`Equity`, `Future`, `Option`, `Index`, `src/instrument.rs:20-29`) is forked by `tantra-runtime-api::wire::InstrumentKind` (10 variants: `Etf`, `Bond`, `Ipo`, `Fx`, `MutualFund`, `Other`), and `CorporateAction` is defined incompatibly in three downstream places (`tantra-ledger`, `tantra-market-compute`, `tantra-market-store`).
3. `WireEnvelope` (`src/wire.rs`) lacks a canonical `Provenance { source, quality, as_of, age_ms }` contract, and `API_VERSION` in `src/lib.rs:245` still exports `"v1"`.

## Why

L0 kept minimal 4-kind instrument metadata while L1/L2/L3 crates independently extended wire enums and corporate action models without hoisting shared DTOs to `tantra-core`.

## How to close it

1. Define `BrokerSymbolRef`, `LotUnitMode` (`Units`, `Contracts`), and `quotation_multiplier: Decimal` (default `Decimal::ONE`) in `tantra-core::instrument`.
2. Expand `tantra_core::InstrumentKind` additively so `tantra-runtime-api` re-exports it directly instead of forking, and add a canonical `CorporateAction` (`Split`, `Bonus`, `Dividend`, `Rights`, `Demerger`, `Merger`, `SymbolRename`, `Allotment`) in `tantra-core`.
3. Add `DataQuality` and `Provenance` in `tantra-core::wire`, retire `API_VERSION = "v1"` once `tantra-ffi` switches to `REST_API_VERSION` (`"v2"`), and test round-trip serde + `JsonSchema` in `tests/` (`make prod`).
