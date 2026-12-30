# Gap 0025 — `BrokerSymbolRef` token cross-reference, `Provenance` wire metadata, and unified `InstrumentKind`/`CorporateAction`

- **Status**: partially closed (2026-12-30)
- **Plan**: [`0010`](../plans/0010-canonical-kernel-order-instrument-and-port-contracts.md) (root [`0037`](../../../docs/plans/0037-systematic-categorized-api-architecture.md), root gap [`0035`](../../../docs/gaps/0035-openapi-v2-anyvalue-and-wire-id-fragmentation.md))

## Done (`032a1fd`, schema v27)

`BrokerSymbolRef` + `LotUnitMode` + `quotation_multiplier` on `Instrument::broker_refs`; `DataQuality`/`Provenance` in `wire`; `InstrumentKind` widened to the 11-kind superset of the runtime-api fork (`Ord` derived); `CorporateAction` hoisted from `tantra-ledger` with an unchanged serde shape (ledger re-exports it, `action_id()` via `CorporateActionExt`, ledger `54c876d`); `API_VERSION = "v1"` deleted (ffi exports `REST_API_VERSION`).

## Remaining

1. `tantra-runtime-api::wire::InstrumentKind` still forks the enum: replace it with `pub use tantra_core::InstrumentKind` and regenerate OpenAPI/clients (runtime plan 0020, L3).
2. `CorporateAction` lacks `Rights`, `Merger`, `SymbolRename`; add them together with their ledger apply logic (ledger plan 0008) so no variant is accepted and silently ignored.
3. `tantra-market-compute` `CorporateActionType`/`CorporateActionEvent` and `tantra-agent-chat-tools` `CorporateAction` still define their own shapes; map them onto the core enum (market plan 0010, agent plan 0023).
