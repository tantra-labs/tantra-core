# 0007 — Old single-session call and shared IST golden vectors

**Status**: open (narrowed 2026-12-21) · **Severity**: low

Sessions, day navigation and time zones landed in schema v16, `sessions_for_date` is required (`67e19bc`), and every implementor uses it (`tantra-market` `307de68`).

## What's left

1. The deprecated `TradingCalendar::session_for_date` still exists. Only `tests/calendar_tests.rs` calls it.
2. No shared vectors for "which trading day is this instant" (18:29 and 18:30 UTC, holidays, month and year ends) that both Rust and Python tests read. Moved here from root gap 0020.

## How to close it

1. Delete the method and its forwarding impl; move the two test assertions to `sessions_for_date`.
2. Add `tests/golden/ist_trading_day.json`; read it in core, `tantra-risk` (`trading_day`) and the `tantra-ffi` pytest suite.

**Verification**: `make check`, `make schema-check`, `make prod`; `pytest -q` in `tantra-ffi`.
