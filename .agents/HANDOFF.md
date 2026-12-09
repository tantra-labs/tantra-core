# HANDOFF — tantra-core

**Status**: **Wave 1 provider-side COMPLETE (2026-12-09)** — `SCHEMA_VERSION = 21` (`schema/compatibility/v7..v21` frozen, `make schema-check` + `wasm32` green); `tantra-research` extracted (`5b298a5`, Plan `0026` Ph 1.1); ISP ports (`f49252e`, Ph 1.2), statutory tables (`95d84db`, Ph 0.3, gap `0016` closed `4bd751e`), `PerformanceSummary` (`0e548b7`, Ph 0.2), and `LotClassification` (gap `0015` closed) landed.

## Phase / Slice Status

- **Closed in Wave 1**: `0016` (`4bd751e`, statutory rates moved to core & `tantra-market-compute` migrated), `0015` (`8fafbff` + `tantra-ledger` `383f2e1` `LotClassification`). Earlier (`0001`–`0005`, `0008`, `0011`–`0012`) in [`docs/gaps/README.md`](../docs/gaps/README.md#closed-gaps).
- **Provider-done, consumer-pending (`v13`–`v21`)**: `0006` (`f175b39`, market `c3d3097`; `tantra-agent` `0029` & `tantra-runtime` `0058` remain), `0007` (`96157f2`, v16), `0009` (`5562006`, v15, market `9b395ae`; adapters `0020` & runtime `wire::Bar` remain), `0010` (`5bb0003`, v13; `tantra-ffi` `0016` parity vector remains), `0013` (`8cfcad4`, v17; agent `0029`, risk literal, web `0088` remain), `0014` (`6757ca1`, v18; runtime `0044`/`0056`, strategies `0021`, web `0093` remain).
- **Plan `0026` Ph 0–1**: Ph 0.2 (`0e548b7`), Ph 0.3 (`95d84db`), Ph 1.1 (`5b298a5` `crates/tantra-research`), Ph 1.2 (`f49252e` `Clock`, `SessionStorePort`, `OrderCorrelationPort`, `ExecutionPort`, `MarketDataPort`, `SubscriptionPort`).
- **Deferred breaking/follow-up gaps**: [`0017`](../docs/gaps/0017-taxlot-total-basis-money.md) (`TaxLot` total-basis `Money`) and [`0018`](../docs/gaps/0018-typed-place-order-decision.md) (`Decision::PlaceOrder` typed `InstrumentId`/`AlgoId`, schema v22; additive helpers `2201db6` landed).

## Decisions & Discoveries

- Zero-floats: `rust_decimal` `maths` keeps `ln`/`sqrt` pure `Decimal`; `libm` handles `erf`/`erfc`. Zero-I/O, zero wall-clock, zero `uuid/v4`, zero inline `#[cfg(test)]` in `src/`.
- `schema/domain/domain_schema.json` is generated (`make schema`), never hand-edited; every `SCHEMA_VERSION` bump must freeze `schema/compatibility/v<N>_domain_schema.json` + golden corpus (`make schema-freeze`) and keep N-2 compatibility.

## Immediate Next Step

- **Wave 3/4 consumer coordination**: Once `tantra-runtime` (`0058`, `0056`) and `tantra-ffi` (`0016`) migrate onto `v13`–`v21`, execute breaking `v22` changes for `0017` (`TaxLot` total-basis `Money`), `0018` (typed `Decision::PlaceOrder`), and Plan `0006` R5 (`DatasetId`/`TradeId`/`VenueOrderId` `try_new`), then close remaining gaps `0006`–`0014`.

## Operating Invariants

- Canonical profile `prod`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `cargo test --workspace --profile prod`, `cargo check --workspace --target wasm32-unknown-unknown --profile prod`, `make schema-check`.
