# Gap 0024 — `ModifyRequest`, `CancelRequest`, orthogonal `OrderVariety`, and L0 execution port completeness

- **Status**: open (2026-12-30)
- **Plan**: [`0010`](../plans/0010-canonical-kernel-order-instrument-and-port-contracts.md) (root [`0037`](../../../docs/plans/0037-systematic-categorized-api-architecture.md))
- **Target Scope**: `tantra-core/src/{order,product,ports}.rs`

## What's stubbed or hardcoded

1. `ModifyRequest` (`src/order.rs:146-161`) has **no `order_id` (`VenueOrderId`)**, **no `client_order_id` (`ClientOrderId`)**, **no `new_trigger_price`**, **no `new_order_type`**, **no `new_tif`**, **no `new_disclosed_qty`**, **no `variety`/`leg`**, and types `algo_id` as raw `String` rather than `AlgoId`. `ExecutionGateway::modify(&mut self, &ModifyRequest)` (`src/ports.rs:212`) and `ExecutionPort::modify(&self, &ModifyRequest)` (`src/ports.rs:251`) therefore cannot target a specific resting order when an account holds more than one working order on an instrument.
2. `CancelRequest` (`src/order.rs:124-137`) uses raw `Uuid` and `Option<String>` for `algo_id`, lacks `order_id: Option<VenueOrderId>` and `variety`/`leg` (needed by Zerodha `DELETE /orders/{variety}/{id}`, AngelOne `variety`, and Dhan `/v2/super/orders/{id}/{leg}`), and is bypassed by `ExecutionPort::cancel(&self, &VenueOrderId)`.
3. `OrderRequest` (`src/order.rs:167-197`) omits `disclosed_quantity: Option<Quantity>` and `variety: OrderVariety`; `TimeInForce` (`src/order.rs:76-86`) omits `Ttl { minutes: u16 }`; `Product` (`src/product.rs:14-31`) conflates holding margin (`Delivery`, `Intraday`, `Normal`, `Mtf`) with order structure (`CoverOrder`, `BracketOrder`).
4. Kernel DTOs for GTT/Forever triggers (`Single`/`Oco`), Super Orders (`target_price`, `stop_loss_price`, `trailing_jump`), position-aware `SmartOrderSpec`, `PositionConvertRequest`, and pre-trade `MarginBreakdown` do not exist in L0.

## Why

`order.rs` and `ports.rs` were originally scoped to minimal paper market/limit placements before real multi-variety broker lifecycles (Dhan v2 Super/Forever, Zerodha variety URLs, AngelOne SmartAPI) were audited end-to-end.

## How to close it

1. Add `OrderVariety` and `OrderLeg`; keep additive `SCHEMA_VERSION` compatibility on `Product`, `OrderRequest`, `ModifyRequest`, `CancelRequest`, and `TimeInForce`.
2. Add validation on `ModifyRequest::try_new` requiring `(order_id.is_some() || client_order_id.is_some())` and at least one changed field.
3. Add `Decimal`-only `GttOrderSpec`, `SuperOrderSpec`, `SmartOrderSpec`, `PositionConvertRequest`, and `MarginBreakdown` DTOs + synchronous port traits (`MarginPort`, `GttPort`, `AccountBookPort`) in `ports.rs`.
4. Bump `SCHEMA_VERSION`, freeze `schema/compatibility/`, and verify with property/unit tests in `tests/` and `make prod`.
