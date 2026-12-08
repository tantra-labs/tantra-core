# 0018 — `Decision::PlaceOrder` uses stringly instrument and algo-id fields

**Status**: open (2026-12-08)
**Area**: `tantra-core` `Decision` · **Severity**: medium
**Consumer**: `tantra-risk` 0012 (instrument-keyed gate; NSE assumption)

## What's stubbed or hardcoded

`Decision::PlaceOrder` carries instrument and algo-id as plain strings, so `RiskEngine::check_decision` keys orders as NSE and algo ids are unvalidated. Additive helpers already landed in core `2201db6`: `AlgoId::parse`, `InstrumentId::parse_qualified`, `Decision::typed_algo_id`.

## How to close it

1. `PlaceOrder.instrument: InstrumentId`; algo-id fields become `AlgoId`.
2. `SCHEMA_VERSION` v22, `make schema-freeze`, golden vector updates, N-2 compat check.
3. Migrate consumers first or in the same change: `tantra-ffi` `ffi-py` `decision.rs`; `tantra-runtime-api-rest` `stream.rs`; agent crates `agent-core`, `agent-replay`, `agent-mcp`, `agent-chat-tools`, `trader-loop`.

## Verify

`tests/` serde round trip + negative (bad algo id, unqualified instrument); `make schema-check`; `make prod` in core and each consumer workspace.

## Dependencies

`tantra-risk` 0012; consumers `tantra-ffi`, `tantra-runtime`, `tantra-agent`.
