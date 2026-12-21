# 0009 — `Bar` lacks interval, OHLC invariants and unambiguous timestamp semantics

**Status**: open
**Filed**: 2026-11-23 — workspace design review (root plan 0021) · **Kind**: design-flaw · **Severity**: medium
**Plan**: [0006](../plans/0006-design-review-2026-11.md)

## Done (SCHEMA_VERSION 15)

- `Bar.interval: Timeframe` (required); `timestamp` is the bar OPEN time, UTC, half-open `[timestamp, timestamp+interval)`.
- `Bar::try_new` + `#[serde(try_from = "BarWire")]` enforce `high >= max(open, close)`, `low <= min(open, close)`, `high >= low` (typed `CoreError::InvalidBar(BarViolation)`); volume is non-negative via `Quantity`.
- Tests `tests/bar_tests.rs` (golden `tests/golden/bar.json`, proptest). v15 snapshot frozen; documented compat exemption for `Bar` / `MarketEvent` bar variant (`schema/compatibility/README.md`).

## Remaining

1. ~~Per-broker normaliser golden vectors, market repo~~ N/A: `tantra-market-dhan`/`-zerodha` have no bar normaliser (tick/quote only). Adapters (Python) step remains.
2. ~~Retire the f64 `wire::Bar`~~ done 2026-12-21 (`tantra-market` plan 0008): deleted; `tantra-market-store` hands out `tantra_core::Bar`, and `tantra-runtime` uses it unconverted.
3. Close this gap once the Python adapters golden vectors land.

## Related

- Extends root plan 0019 P4.3 (retire downstream `Bar` duplicate).
- Closed gap `0003` (`README.md#closed-gaps`), closed gap `0004` (`README.md#closed-gaps`, `schema/compatibility/README.md`).
