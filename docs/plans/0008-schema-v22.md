# 0008 — Schema v22: lot cost basis, typed `PlaceOrder`, commodity class in fee requests

**Status**: In Progress (2026-12-24): W1 done · root plan 0027 step 9
**Scope**: `tantra-core` (provider), then `tantra-ledger`, `tantra-risk`, `tantra-market`, `tantra-agent`, `tantra-runtime`, `tantra-ffi`, `tantra-ui`

## 0. Executive Summary & Objective

One `SCHEMA_VERSION` bump (21 -> 22) for three wire changes, so consumers migrate once:

1. `TaxLot` gets an exact total cost basis as `Money` (core gap 0017).
2. `Decision::PlaceOrder` carries a typed `instrument: InstrumentId` and `algo_id: AlgoId` (core gap 0018).
3. `FeeEstimateRequest` gets `commodity_class: Option<CommodityClass>` (market gap 0019 item 1).

Step 9 changes types and keeps behaviour. Using the new fields is step 10 (risk 0012, ledger 0021, runtime 0058).

## 1. Context & Gaps Covered

| Gap | What step 9 does | What stays open |
|---|---|---|
| core 0017 | `TaxLot.cost_basis`, basis helpers, legacy read | closes |
| core 0018 | typed `PlaceOrder`, `AlgoId` on every decision variant, prompt grammar | closes |
| market 0019 | item 1: `CommodityClass` in core, field on the request, port uses it | item 2 (fill the class from `tantra-data` MCX metadata) stays in market 0019 |
| risk 0012, ledger 0021, runtime 0058 | type migration only | step 10 |

Facts (checked 2026-12-24): `SCHEMA_VERSION = 21` (`src/lib.rs`), read window N-2. `InstrumentId` serialises as an object `{exchange, symbol, token?, isin?}`; `AlgoId` as a bare string (`AlgoId::parse` checks `^[A-Za-z0-9_-]{4,32}$`, `AlgoId::new` does not). `Money` has `notional`, `checked_add`/`checked_sub` (currency-checked), `quantize`. Lots carry no currency today; the domain is INR. `tests/schema_compat_recursive.rs` diffs every frozen `schema/compatibility/vN_domain_schema.json`; deliberate breaks are listed as exemption consts. `openapi.v2.json` and `api-schema.d.ts` embed none of the three types, so the REST regeneration chain is not triggered.

## 2. Component Specifications & Phases

### Decisions

1. **`TaxLot.cost_basis: Money`** is the total basis of the original `quantity` and never changes. `entry_price` stays (about 30 readers). Basis of any quantity `q` is `basis_of(q) = cost_basis * q / quantity` rounded half-even to 2 decimals, with `basis_of(quantity) == cost_basis` exactly. A match of `m` units from `r` remaining takes `basis_of(r) - basis_of(r - m)`, so matched parts plus the remainder always add up to `cost_basis` with no rounding loss. Helpers: `TaxLot::basis_of`, `remaining_basis`, `matched_basis(m)`. Ledger matching keeps using `entry_price` until step 10.
2. **Legacy lots**: `#[serde(from = "TaxLotRaw")]` with `cost_basis: Option<Money>`. When absent: `entry_price * quantity` (checked; overflow is a read error) in the venue currency (`Exchange::currency`, INR for every venue today). Always serialised. The schema shows `cost_basis` as optional, so the change is additive.
3. **Currency** comes from the `Money` the creator passes; ledger fill paths use `Money::notional(price, qty, Currency::Inr)`. Lots in other currencies are not planned (ledger 0028 is on hold). If they arrive, the currency is already carried.
4. **`PlaceOrder.instrument: InstrumentId`** serialises as the object (same as `ModifyOrder`). Read accepts the object or a qualified string `"NSE:RELIANCE"` (`InstrumentId::parse_qualified`). A bare symbol under `instrument` is rejected with "use EXCHANGE:SYMBOL" (defaulting would hide NFO/MCX mistakes).
5. **Legacy `symbol` key** (v20/v21 payloads): read through a `PlaceOrderRaw` with `instrument` and `symbol` both optional. A bare `symbol` becomes NSE equity, which every stored v20/v21 decision already assumed (risk 0012). Never written.
6. **`algo_id: AlgoId`** on `PlaceOrder` and `ModifyOrder`, `Option<AlgoId>` on `CancelOrder`/`CancelAll`, checked with `AlgoId::parse` while deserialising the decision only (`deserialize_with`). `AlgoId`'s own `Deserialize` stays unchecked for other users. `typed_algo_id` stays, infallible.
7. **Schema break**: the `PlaceOrder` field change is a breaking schema diff against v7..v21. It is exempt in `schema_compat_recursive.rs` through a documented const (`PLACE_ORDER_INSTRUMENT_V22`, same pattern as `BAR_INTERVAL_EXEMPT_PREFIXES`); read compatibility is covered by the legacy serde tests. A v21 reader cannot read a v22 `PlaceOrder`.
8. **`CommodityClass`** moves to core next to `FeeProduct` (`Agri`/`NonAgri`, default `NonAgri`, same serde). `tantra-market-compute` re-exports it. `FeeEstimateRequest.commodity_class` is `#[serde(default, skip_serializing_if = "Option::is_none")]`; the market port passes `unwrap_or_default()`.
9. **Model-facing grammar**: `tantra-agent-core` `prompt/render.rs` says `instrument "EXCHANGE:SYMBOL"`; the universe check compares exchange and symbol. The generated JSON schema shows only the object form of `instrument` (the string and legacy `symbol` forms are read-only extras); W5 checks that no model tool schema is derived from `Decision`, or describes the string form there.

### Waves (provider first; one repo and one commit per wave; `--profile prod` only)

| Wave | Repo | Work | Verify |
|---|---|---|---|
| W1 (done) | core | bump to 22; decisions 1–8; tests: lot serde round trip, legacy lot, basis split proptest (any match sequence adds up), mixed currency rejected, decision string/object/legacy `symbol`, bad algo id, bare symbol under `instrument`, fee request default; golden `decision_placeorder_golden.json` in the new form plus a legacy sample; `make schema-freeze` | `make test`, `make schema-check`, wasm32 check, `make prod` |
| W2 | ledger | `cost_basis` in every `TaxLot` literal (demerger and split lots: basis from the parent via `checked_sub`); `commodity_class: None` in fee requests | `make test`, `make prod` |
| W3 | risk | new `PlaceOrder` fields in `engine.rs`, `tool_hints.rs` and tests (keying by instrument is step 10) | `make test`, `make prod` |
| W4 | market | re-export `CommodityClass`, port passes the request's class, agri golden test through the port | targeted tests, `make prod` |
| W5 | agent | decision 9; `agent-core`, `agent-replay`, `agent-mcp`, `agent-chat-tools`, `agent-trader-loop`; fixtures and `docs/design/code-decision.md` (split in two if large) | targeted tests, `dependency_rules`, `make prod` |
| W6 | runtime | `TaxLot` literals (api, persistence, server), `stream.rs`; check `openapi.v2.json` stays unchanged | targeted binaries one at a time, `make prod` |
| W7 | ffi | `tantra-ffi-py` `decision.rs`; never stage the unrelated `Cargo.lock` change | `cargo check --workspace --profile prod`, `maturin develop --profile prod`, `pytest -q` |
| W8 | ui | `commodity_class: None` in `ui-core` and `ui-wasm` | `make test`, wasm32 check, `make prod` |
| W9 | docs | close core 0017 and 0018, mark market 0019 item 1 done, delete this plan, root plan 0027 | `python3 scripts/check_backlog.py` |
