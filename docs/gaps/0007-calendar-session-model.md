# 0007 — `TradingCalendar` has a fixed UTC offset, a single unvalidated session per date and no day navigation

**Status**: open
**Filed**: 2026-11-23 — workspace design review (root plan 0021) · **Kind**: design-flaw · **Severity**: medium
**Plan**: [0006](../plans/0006-design-review-2026-11.md)

## Done (SCHEMA_VERSION 16)

- `SessionKind` + `SessionWindow { kind, overnight }` (serde-defaulted, legacy payloads parse); `SessionWindow::try_new` and half-open `contains` (overnight wrap supported); typed `CoreError::InvalidSession`.
- Provided trait methods: `sessions_for_date`, `venue_tz` (default `"UTC"`), `prev_trading_day`, `trading_days_between` (`[from, to)`), `add_trading_days`; bounded `next_trading_day`; `is_market_open` handles overnight spill. `session_for_date` kept as a deprecated shim.
- Tests: `tests/calendar_tests.rs`.

## Remaining

1. Downstream implementors (`tantra-market-finance`, `tantra-runtime` NSE calendar) override `sessions_for_date` / `venue_tz` and drop `session_for_date` (see [0006](0006-canonical-priceband-and-calendar-trait.md)).
2. Make `venue_tz` visible in the schema if a consumer needs it (currently trait-only).
3. Remove the deprecated `session_for_date` shim one release after 1.

## Related

- Root gap 0019 (calendar single source) and root gap 0020 (IST trading day vs UTC).
- [0006](0006-canonical-priceband-and-calendar-trait.md) depends on this shape; closed gap `0003` (`README.md#closed-gaps`) shares the `try_new` pattern.
