# HANDOFF — tantra-core

**Status** (2027-01-01): `SCHEMA_VERSION = 32` (`schema/compatibility/` frozen through v32). Open: `0020`; partially closed `0023`, `0025` (downstream adoption), `0026` (item 4); plan `0010` Phase 2 adoption left.

## Phase / Slice Status

- **Done 2027-01-01 (root plan 0038 Wave R3)**: v32 gap `0026` item 3: `ExtensionManifest`/`ParamFieldSpec` (`src/extension.rs`), `ArtifactBlock`/`OrderBasketProposal` (`src/artifact.rs`), `WeightingModelSpec::extension`. Consumers: ffi `0020` (`@tantra.extension` SDK), runtime `0083` (`ResearchWorker`), ui-web `0098` (`ExtensionFormRenderer`/`ArtifactRenderer`).
- **Done 2027-01-01 (root plan 0038 Wave R1)**: v31 gap `0026` items 1-2: `FreshnessPolicy`/`MarkFreshness`/`FreshnessReport` + `trading_sessions_between` (`src/freshness.rs`), `CapitalDeploymentPolicy`/`DipTriggerSpec`/`DipMetric`/`WeightingModelSpec` (`src/deployment.rs`). Consumers: ledger `0034` (evaluator), runtime `0082` (rebalance freshness gate).
- **Done 2026-12-30 (root plan 0037, plan 0010)**: v25 `OrderVariety`/`OrderLeg`, `TimeInForce::Ttl`, targetable `ModifyRequest`/`CancelRequest` with `validate()`, GTT/Super/Smart/convert/margin DTOs + `MarginPort`/`GttPort`/`AccountBookPort` (`17f4aca`); v26 `OrderRequest.variety`/`disclosed_quantity` (`57c9aef`, `variety` omitted on the wire when `Regular`); v27 `BrokerSymbolRef`, `Provenance`, 11-kind `InstrumentKind`, canonical `CorporateAction`, `API_VERSION` removed (`032a1fd`); v28 `FeeBreakdown.dp_charges` (`3c1e093`). `Product::CoverOrder`/`BracketOrder` stay until tantra-exec plan 0006 migrates callers to `OrderVariety`.
- **Done 2026-12-29 (root plan 0033)**: `InstrumentId::canonical_listing()` / `try_new_listing()` drop `-EQ/-BE/-BZ/-SM` on NSE/BSE only, exchange kept (`1a3d64d`). `try_new` stays lossless.
- **Open**: gap `0020` (private inners on `DatasetId`/`TradeId`/`VenueOrderId`, `Isin::try_new`).
- Done (git history): v24 signals reconcile (`7c4c7c2`, gap 0019), session lease/egress ports (`83e943e`, plan 0028), v22 `TaxLot.cost_basis` + typed `Decision::PlaceOrder` (`5d0336f`), Wave 1 provider work and plan 0026 Ph 0–1.

## Decisions & Discoveries

- Zero-floats: `rust_decimal` `maths` keeps `ln`/`sqrt` pure `Decimal`; `libm` handles `erf`/`erfc`. Zero-I/O, zero wall-clock, zero `uuid/v4`, zero inline `#[cfg(test)]` in `src/`.
- `schema/domain/domain_schema.json` is generated (`make schema`), never hand-edited; every `SCHEMA_VERSION` bump freezes `schema/compatibility/v<N>_domain_schema.json` + golden corpus (`make schema-freeze`) and keeps N-2 compatibility.
- `Decision` reads the legacy `symbol` key (bare -> NSE) but writes only `instrument`; a v21 reader cannot read a v22+ `PlaceOrder` (exemption in `tests/schema_compat_recursive.rs`).

## Immediate Next Step

- Gap `0026` item 4 (Wave R2). Gap `0025` remaining items ride with ledger 0008 / market 0010 / runtime 0020; then gap `0020`.

## Operating Invariants

- Canonical profile `prod`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `cargo test --workspace --profile prod`, `cargo check --workspace --target wasm32-unknown-unknown --profile prod`, `make schema-check`.
