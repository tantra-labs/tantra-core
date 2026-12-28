# HANDOFF — tantra-core

**Status** (2026-12-28): `SCHEMA_VERSION = 24` (`schema/compatibility/` frozen through v24). One open gap (`0020`). In flight: root plan 0033 step 1.

## Phase / Slice Status

- **In flight — root plan [0033](../../docs/plans/0033-equity-series-canonical-instrument-ids.md) step 1**: `InstrumentId::canonical_listing()` / `try_new_listing()` + `EQUITY_SERIES_SUFFIXES` drop `-EQ/-BE/-BZ/-SM` on NSE/BSE only, keeping the exchange (`NSE:X-EQ` -> `NSE:X`, `BSE:X-EQ` -> `BSE:X`). `try_new` stays lossless. Tests: `tests/instrument_listing_tests.rs`.
- **Open**: gap `0020` (private inners on `DatasetId`/`TradeId`/`VenueOrderId`, `Isin::try_new`).
- Done (git history): v24 signals reconcile (`7c4c7c2`, gap 0019), session lease/egress ports (`83e943e`, plan 0028), v22 `TaxLot.cost_basis` + typed `Decision::PlaceOrder` (`5d0336f`), Wave 1 provider work and plan 0026 Ph 0–1.

## Decisions & Discoveries

- Zero-floats: `rust_decimal` `maths` keeps `ln`/`sqrt` pure `Decimal`; `libm` handles `erf`/`erfc`. Zero-I/O, zero wall-clock, zero `uuid/v4`, zero inline `#[cfg(test)]` in `src/`.
- `schema/domain/domain_schema.json` is generated (`make schema`), never hand-edited; every `SCHEMA_VERSION` bump freezes `schema/compatibility/v<N>_domain_schema.json` + golden corpus (`make schema-freeze`) and keeps N-2 compatibility.
- `Decision` reads the legacy `symbol` key (bare -> NSE) but writes only `instrument`; a v21 reader cannot read a v22+ `PlaceOrder` (exemption in `tests/schema_compat_recursive.rs`).

## Immediate Next Step

- Finish plan 0033 step 1 (review, then `make prod`, commit). Then gap `0020`.

## Operating Invariants

- Canonical profile `prod`: `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `cargo test --workspace --profile prod`, `cargo check --workspace --target wasm32-unknown-unknown --profile prod`, `make schema-check`.
