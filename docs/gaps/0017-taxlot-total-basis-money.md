# 0017 — `TaxLot` carries per-unit `Decimal` basis, not total-basis `Money`

**Status**: open (2026-12-08)
**Area**: `tantra-core` `TaxLot` · **Severity**: medium
**Consumer**: `tantra-ledger` 0021 (remaining: demerger cost apportionment, cash-in-lieu)

## What's stubbed or hardcoded

`TaxLot` stores cost basis per unit as a bare `Decimal`. Corporate actions (demerger basis split, cash-in-lieu) need an exact total basis with a currency; per-unit division loses precision and the currency is implicit.

## How to close it

1. Add total-basis `Money` to `TaxLot` (validated, currency-checked via `checked_add`/`checked_sub`); derive per-unit basis on demand with explicit rounding.
2. Keep legacy payloads deserialising; bump `SCHEMA_VERSION`, `make schema-freeze`, golden vectors.
3. Ripples to migrate in the same wave: `tantra-ledger` (lots, demerger), `tantra-runtime` (persistence, api), `tantra-ffi` (lot bindings).

## Verify

`tests/` property tests (basis round trip, no precision loss across split), `make schema-check`, wasm32 `--profile prod`, `make prod`.

## Dependencies

Blocks `tantra-ledger` 0021 remainder; downstream `tantra-runtime` 0058(d), `tantra-ffi`.
