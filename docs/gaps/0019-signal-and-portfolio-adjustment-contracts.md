# 0019 — Consolidate DDD signal, trade-intent, and stop-invalidation contracts

**Status**: open
**Filed**: 2026-12-24 · **Kind**: ddd / domain-contracts · **Severity**: medium

## What's stubbed or hardcoded

- `tantra-core` duplicates signal domain concepts across `src/signal.rs` (`Signal`) and `src/signals.rs` (`StrategySignal`, `PositionIntent`), and hardcodes a concrete strategy identifier (`ELEPHANT_EDGE_SIGNAL_GENERATOR = "elephant_edge"`) inside L0 (`core` plan `0006` R2).
- `PositionIntent` / `StrategySignal` (`signals.rs`) and `PositionSizingRequest` (`sizing.rs`) lack rich self-validating value objects for zone-native stop edges (`Z_opposite_edge` / `whole_zone_back_edge`), `StopInvalidationMode` (`Close`, `Touch`, `SweepShield`), and partial scale-in/scale-out tranches (`E1/E2`, `3R/5R/7R`), forcing downstream crates to pass ad-hoc flags or duplicate logic.

## Why

Per `.agents/rules/coding-and-ddd.md` and `architecture-and-coupling.md`, L0 `tantra-core` owns the ubiquitous language through rich, self-validating value objects and synchronous ports (`PositionSizer`), with zero concrete strategy names or downstream coupling. Consolidating these contracts in L0 eliminates duplicate DTOs across `tantra-market`, `tantra-runtime`, and `tantra-strategies`.

## How to close it

1. Reconcile `src/signal.rs` and `src/signals.rs` into one canonical DDD signal/intent vocabulary (`Signal`, `PositionIntent`, `StopInvalidationMode`, `PartialLadderSpec`) with self-validating `try_new` invariants (`Decimal`-only, zero I/O, zero wall clock, closed schema `#[serde(deny_unknown_fields)]`).
2. Remove `ELEPHANT_EDGE_SIGNAL_GENERATOR` from `tantra-core` (strategy IDs live in L6 step manifests / L3 `AlgoId`).
3. Ensure `PositionSizer` (`src/ports.rs`) and `PositionSizingRequest` (`src/sizing.rs`) accept `PositionIntent` + `StopInvalidationMode` cleanly so portfolio sizing and risk-budget allocation remain decoupled from signal extraction.
4. Regenerate `tantra-core/schema/domain/domain_schema.json` and add unit/proptest + golden schema vectors under `tests/`.

**Verification**: `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `make schema-check`, `cargo test --workspace --profile prod`, `make prod`.

## Related

- `tantra-core` plan `0006` (R2 signal consolidation); root plan `0027` step 39.
- Consumers: `tantra-market` gap `0026`, `tantra-runtime` gap `0069`, `tantra-strategies` gap `0022`.
