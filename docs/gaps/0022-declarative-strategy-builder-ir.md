# Gap 0022 — Declarative Strategy Builder IR (`StrategyBuilderSpec`)

- **Status**: Open (2026-12-28)
- **Plan**: root [`0035`](../../../docs/plans/0035-ai-autonomous-strategy-builder-and-recommendation.md) (`0027` §4)
- **Target Scope**: `tantra-core`, `tantra-research`

## Problem

Strategies evaluated in `StrategyLoopPort` are currently dispatched from a small hardcoded enum (`elephant_edge_v3`, `mammoth_footprint`, `orb_15`), requiring new Rust/Python code for each strategy variation. There is no canonical L0 declarative Strategy Builder IR that composes `IndicatorCatalog` indicators, entry/exit predicates, `TradeManager` presets, and bounded parameter ranges.

## Required Changes

1. Define `Decimal`-only `StrategyBuilderSpec` DTOs in `tantra-core` / `tantra-research`:
   - Indicator bindings (referencing `IndicatorCatalog` names + `Decimal` params).
   - Composable entry/exit rule predicates (crosses, thresholds, regime gates, pattern triggers).
   - Stop/target/sizing policy bindings (`TradeManager` preset or explicit `StopInvalidationMode` + `PartialLadderSpec`).
   - Bounded parameter override/sweep ranges for optimization.
2. Add structural validation (`validate()`) with explicit bounds (max indicators, max rules, finite positive `Decimal`s) and unit tests in `tests/`.

## Verification

- `make prod` and `cargo clippy --workspace --all-targets --profile prod -- -D warnings` pass.
