# 0010 — Inline `Decimal` serialization is not pinned to a canonical representation

**Status**: open (core implementation landed uncommitted; residual items below)
**Filed**: 2026-11-23 — workspace design review (root plan 0021) · **Kind**: deployment · **Severity**: low (was medium)
**Plan**: [0006](../plans/0006-design-review-2026-11.md)

## Done (SCHEMA_VERSION 13)

- `src/decimal_wire.rs` (`serialize`/`deserialize`, `option`, `vec`): emits the normalised positional string (`1.50 -> "1.5"`, `1E+2 -> "100"`, `-0 -> "0"`); accepts strings (incl. scientific) and JSON integers; rejects floats.
- `#[serde(with = "crate::decimal_wire[::option|::vec]")]` + `#[schemars(with = ...)]` applied to every bare `Decimal`/`Option<Decimal>`/`Vec<Decimal>` field of serde-derived types (`Money.amount`, `Instrument.tick_size`, `PriceBand.band_pct`, analytics, dossier, options, sizing, trade plan, ...).
- Tuple/map nested decimals (`Level.band`, `OrderBlock.zone`, `ma_values`, `ScreenerRow.metrics`) use `decimal_wire::{pair,triple_vec,btree_map_string}`.
- Normalisation decision: always `normalize()` (scale is not preserved on the wire).
- Golden vectors: `tests/golden/decimal_wire.json`; tests: `tests/decimal_wire_tests.rs` (golden, Option/Vec, Money/PriceBand, proptest round trip + idempotence).
- Schema regenerated; `v13_domain_schema.json` frozen (Decimal regex `pattern` dropped, so the schema only loosens).

## Remaining

1. Python parity vector in `tantra-ffi` consuming `tests/golden/decimal_wire.json` (out of this repo).
2. Close this gap (delete doc, move to Closed in the index) once 1 lands.

## Related

- Root gap 0015 (pricing and quant math single source) and root gap 0018 (lakehouse manifest/ref byte-compat fixtures).
- closed gap `0004`, closed gap `0003` (`README.md#closed-gaps`).
