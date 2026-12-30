# 0010 — Canonical Kernel Order, Symbology, Provenance, and Port Contracts

**Status**: Proposed (2026-12-30)  
**Master Plan**: root [`0037`](../../../docs/plans/0037-systematic-categorized-api-architecture.md)  
**Target Scope**: `tantra-core` (`src/order.rs`, `src/product.rs`, `src/instrument.rs`, `src/ports.rs`, `src/wire.rs`)

---

## 0. Executive Summary & Objective

Harden `tantra-core` (L0 Shared Kernel, zero-I/O, zero-clock, zero-floats) so that every downstream L1–L6 bounded context shares lossless, unambiguous value objects and synchronous port contracts across all 12 API categories (`C1`–`C12`), closing the broken order-modification, product-vs-variety conflation, symbology cross-reference, and wire-provenance gaps uncovered during the platform API audit.

---

## 1. Context & Gaps Covered

| Gap | Summary |
|---|---|
| [`0024`](../gaps/0024-order-variety-modify-cancel-and-execution-port-completeness.md) | Fix `ModifyRequest` (`order_id`/`client_order_id`/`new_trigger_price`/`new_order_type`/typed `AlgoId`), decouple `OrderVariety` from `Product`, add `disclosed_quantity` & `TimeInForce::Ttl`, and define GTT/Super/Smart/Basket kernel DTOs & synchronous port extensions |
| [`0025`](../gaps/0025-broker-symbol-xref-provenance-and-unified-corporate-actions.md) | Add `BrokerSymbolRef` `(broker, segment, security_id, lot_unit_mode, quotation_multiplier)`, `Provenance` wire metadata, unified `InstrumentKind` & `CorporateAction` taxonomy, and canonical `EXCHANGE:SYMBOL` wire serialization |

---

## 2. Component Specifications & Phases

### Phase 1 — Orthogonal Order Grammar & Execution Ports (`0024`)
1. **Separate `Product` vs `OrderVariety`**:
   - Keep `Product` strictly for margin/settlement treatment (`Delivery`, `Intraday`, `Normal`, `Mtf`), keeping serde aliases for legacy `CoverOrder`/`BracketOrder` deserialization during `N-2` compatibility window (`SCHEMA_VERSION` bump + `make schema-freeze`).
   - Introduce `OrderVariety` (`Regular`, `Amo`, `Cover`, `SuperBracket`, `ForeverGtt`, `Iceberg`, `Auction`) and `OrderLeg` (`Entry`, `Target`, `StopLoss`).
2. **Complete `OrderRequest`, `ModifyRequest`, and `CancelRequest`**:
   - Add `variety: OrderVariety`, `disclosed_quantity: Option<Quantity>`, and `TimeInForce::Ttl { minutes: u16 }` to `OrderRequest`.
   - Fix `ModifyRequest` (`src/order.rs:146-161`) to include `order_id: Option<VenueOrderId>`, `client_order_id: Option<ClientOrderId>`, `variety: Option<OrderVariety>`, `leg: Option<OrderLeg>`, `new_order_type: Option<OrderType>`, `new_price: Option<Price>`, `new_trigger_price: Option<Price>`, `new_qty: Option<Quantity>`, `new_disclosed_qty: Option<Quantity>`, `new_tif: Option<TimeInForce>`, and `algo_id: AlgoId` (validated so at least one identifier and one mutated field are set).
   - Type `CancelRequest.client_order_id` as `Option<ClientOrderId>`, add `order_id: Option<VenueOrderId>`, `variety: Option<OrderVariety>`, `leg: Option<OrderLeg>`, and `algo_id: Option<AlgoId>`.
3. **Conditional, Smart & Margin Kernel Contracts**:
   - Define `Decimal`-only value objects for `GttTriggerKind` (`Single`, `Oco`), `GttOrderSpec`, `SuperOrderSpec` (`target_price`, `stop_loss_price`, `trailing_jump`), `SmartOrderSpec` (target signed `position_size`), `PositionConvertRequest`, and `MarginBreakdown` (`initial`, `span`, `exposure`, `option_premium`, `hedge_benefit`, `final_required`).

### Phase 2 — Symbology Cross-Reference, Provenance & Corporate Actions (`0025`)
1. **`BrokerSymbolRef` & `LotUnitMode`**:
   - Value object capturing `(broker_id, exchange_segment, security_id, exchange_token, lot_unit_mode: LotUnitMode::{Units, Contracts}, quotation_multiplier: Decimal)` so Dhan `NFO` vs `NCO` segment ID collisions and Zerodha MCX contract-count conversions have a typed L0 contract.
2. **Universal `Provenance` Envelope Metadata & Canonical `InstrumentId` Wire Codec**:
   - Add `DataQuality` (`Live`, `Delayed`, `Cached`, `Replay`, `Unavailable` — no `Synthetic` fake fallback) and `Provenance { source, quality, as_of, age_ms }`.
   - Unify `InstrumentKind` (`Equity`, `Etf`, `Future`, `Option`, `Index`, `Bond`, `MutualFund`, `Fx`, `Commodity`) and canonical `CorporateAction` across `core`, `ledger`, `market`, and `runtime-api`; standardize string/object `EXCHANGE:SYMBOL` parsing via `InstrumentId::canonical_listing()`.

### Verification
- All tests in `tests/` (zero inline `#[cfg(test)]`), schema compatibility snapshot frozen (`make schema-freeze`), `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `make prod`.
