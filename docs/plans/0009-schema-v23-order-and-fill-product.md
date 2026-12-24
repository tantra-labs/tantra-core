# 0009 — Schema v23: orders and fills carry their product

**Status**: In progress (2026-12-24): phases 1–4 done (runtime `98144c5`, ledger `0825e33` for phase 4); phase 5 (agent, ffi, ui literals) left. Root plan 0027 step 10 (runtime gap 0058, product type of holdings); operator chose to do this schema change now rather than wait for a later batch.

## 0. Executive Summary & Objective

`OrderRequest` and `FillReport` say nothing about the product (delivery, intraday, F&O carry-forward, MTF, cover or bracket order). Downstream code guesses: the runtime `PortfolioActor` books every fill to `Assets:Holdings:Delivery` (`build_fill_transaction`, runtime gap 0058), and broker adapters choose a product code on their own. The canonical enum already exists: `tantra_core::Product` (`product.rs`: `Delivery`, `Intraday`, `Normal`, `Mtf`, `CoverOrder`, `BracketOrder`, snake_case on the wire with legacy aliases).

Goal: one schema change (v22 → v23) that puts `product: Product` on `OrderRequest` and `FillReport`, carries it from the order to every fill, sends it to the broker, and books each fill to the holdings account of its product.

## 1. Context & Gaps Covered

- Runtime gap 0058, product item ("`PortfolioActor` books every holding as Delivery"). Closing it closes the last step-10 item that needs core.
- The ledger already maps `Product` to its journal product (`tantra-ledger` `journal/contract_notes.rs`: `impl TryFrom<Product> for ProductType`, `Delivery | Mtf → Delivery`, `Intraday | CoverOrder | BracketOrder → Intraday`, `Normal → Err`). `Normal` (F&O carry) cannot be told apart as futures or options without an instrument class, which core does not have.
- Construction sites to update (counted 2026-12-24): `OrderRequest { .. }` literals: exec 38, runtime 21, risk 7, ledger 4. `FillReport { .. }` literals: runtime 22, ledger 12, exec 9, risk 1, agent 1. `FillReport::new(..)` calls (56) keep compiling.

## 2. Component Specifications & Phases

### Decisions

1. `OrderRequest.product: Product` and `FillReport.product: Product`, both `#[serde(default = ...)]` reading as `Product::Delivery` when absent, so v22 payloads, stored rows and event logs still read and mean what they meant before (everything was booked as delivery). A v22 reader cannot be assumed to accept a v23 payload (same documented exemption as v22).
2. `FillReport::new` and `OrderRequest::new` keep their signatures and set `Delivery`; new builders `with_product(Product)` on both. Struct literals add the field.
3. A fill takes the product of its order. Every place that makes a fill from an order copies `order.product`; fills from a broker take the product the broker reports when it reports one, else the order's.
4. Journal: `Delivery`, `Mtf` → `Assets:Holdings:Delivery`; `Intraday`, `CoverOrder`, `BracketOrder` → `Assets:Holdings:Intraday` (the existing ledger mapping); `Normal` → a new `Assets:Holdings:Carryforward` account in the ledger (no guess between futures and options; core's `FeeProduct::Carryforward` already uses the word).
5. `SCHEMA_VERSION = 23`; freeze `schema/compatibility/v23_domain_schema.json`; golden vectors for both types with and without `product`.

### Phase 1 — `tantra-core` (S)
Fields, serde defaults, builders, schema version and frozen schema, tests in `tests/` (legacy payload reads as delivery; round trip of every `Product`; golden vectors). Gates: fmt, clippy, targeted tests, `make prod`.

### Phase 2 — `tantra-ledger`, `tantra-risk` (S)
Literal updates. Ledger: `AccountCode` gains the carry-forward holdings account and a function from `Product` to holdings account (decision 4); fills applied to accounts keep the product. Risk: literals only.

### Phase 3 — `tantra-exec` (M)
Paper simulator, reconcile and recovered-fill paths copy `order.product` into fills. Broker adapters (`zerodha`, `angelone`, `upstox`, `dhan` and the rest) map `order.product` to the broker's code (CNC, MIS, NRML, MTF, CO, BO) instead of choosing one; a product a broker does not support is a typed refusal, not a silent substitute.

### Phase 4 — `tantra-runtime` (M)
REST order body accepts `product` (default delivery); stored orders keep it (a JSON payload needs nothing; a typed column needs a nullable column and migration with delivery as the default); `PortfolioActor::build_fill_transaction` books to the product's holdings account (decision 4); tests for intraday and carry-forward fills. Then plan 0027 rule 7: regenerate `openapi.v2.json`, `tantra-ui-web/src/lib/api-schema.d.ts`, the Python client models and the docs reference.

### Phase 5 — `tantra-agent`, `tantra-ffi`, `tantra-ui` (S)
Literals; ffi order and fill dicts carry `product`; Python client models regenerated in phase 4 are used.

### Closing
Runtime gap 0058 drops the product item; this plan is deleted and recorded in the index; root plan 0027 §1.4 records the commits. Full test suites run once at the end of step 10.
