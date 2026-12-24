# HANDOFF — tantra-core

**Status**: **Schema v22 done (2026-12-24, plan 0008)** — `SCHEMA_VERSION = 22` (`schema/compatibility/v7..v22` frozen, `make schema-check` + `wasm32` green). `TaxLot.cost_basis` (gap 0017) and typed `Decision::PlaceOrder` (gap 0018) closed `5d0336f`; every consumer repo migrated (records: `docs/plans/README.md` 0008). Earlier: Wave 1 provider work (v21, 2026-12-09): `tantra-research` extracted (`5b298a5`), ISP ports (`f49252e`), statutory tables (`95d84db`), `PerformanceSummary` (`0e548b7`), `LotClassification` (gap 0015).

## Phase / Slice Status

- **Closed in Wave 1**: `0016` (`4bd751e`, statutory rates moved to core & `tantra-market-compute` migrated), `0015` (`8fafbff` + `tantra-ledger` `383f2e1` `LotClassification`). Earlier (`0001`–`0005`, `0008`, `0011`–`0012`) in [`docs/gaps/README.md`](../docs/gaps/README.md#closed-gaps).
- **Provider-done, consumer-pending (`v13`–`v21`)**: `0006` (`f175b39`, market `c3d3097`; `tantra-agent` `0029` & `tantra-runtime` `0058` remain), `0007` (`96157f2`, v16), `0009` (`5562006`, v15, market `9b395ae`; adapters `0020` remains), `0010` (`5bb0003`, v13; `tantra-ffi` `0016` parity vector remains), `0013` (`8cfcad4`, v17; agent `0029`, risk literal, web `0088` remain), `0014` (`6757ca1`, v18; runtime `0044`/`0056`, strategies `0021`, web `0093` remain).
- **Plan `0026` Ph 0–1**: Ph 0.2 (`0e548b7`), Ph 0.3 (`95d84db`), Ph 1.1 (`5b298a5` `crates/tantra-research`), Ph 1.2 (`f49252e` `Clock`, `SessionStorePort`, `OrderCorrelationPort`, `ExecutionPort`, `MarketDataPort`, `SubscriptionPort`).
- **Schema v22 (2026-12-24)**: gaps `0017`, `0018` closed (`5d0336f`); `CommodityClass` moved here from `tantra-market-compute` (market 0019 item 1). Decision reads the legacy `symbol` key (bare -> NSE) but writes only `instrument`; a v21 reader cannot read a v22 `PlaceOrder` (documented exemption in `tests/schema_compat_recursive.rs`).

## Decisions & Discoveries

- Zero-floats: `rust_decimal` `maths` keeps `ln`/`sqrt` pure `Decimal`; `libm` handles `erf`/`erfc`. Zero-I/O, zero wall-clock, zero `uuid/v4`, zero inline `#[cfg(test)]` in `src/`.
- `schema/domain/domain_schema.json` is generated (`make schema`), never hand-edited; every `SCHEMA_VERSION` bump must freeze `schema/compatibility/v<N>_domain_schema.json` + golden corpus (`make schema-freeze`) and keep N-2 compatibility.

## Immediate Next Step

- Root plan 0027 step 10 uses v22 in the consumers (risk 0012 re-key on `AlgoId`, ledger 0021 exact demerger basis via `TaxLot::basis_of`, runtime 0058). Still open here: gaps `0006`–`0014` consumer leftovers and plan `0006` R5 (`DatasetId`/`TradeId`/`VenueOrderId` `try_new`).

## Operating Invariants

- Canonical profile `prod`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `cargo test --workspace --profile prod`, `cargo check --workspace --target wasm32-unknown-unknown --profile prod`, `make schema-check`.
