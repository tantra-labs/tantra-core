# Gap 0021 — Livermore Market Key DTOs & `livermore_pyramid` TradeManager Preset

- **Status**: Open (2026-12-28)
- **Plan**: root [`0034`](../../../docs/plans/0034-livermore-market-key-and-pivotal-trading.md) (`0027` §4)
- **Target Scope**: `tantra-core`, `tantra-research`

## Problem

`tantra-core` has `TradeManager` presets (`atr_swing`, `ee_plus`, `pattern_breakout`, `qullamaggie`) and `TradeActionKind::TimeStop`, but lacks canonical L0 value objects for Livermore's 6-state Market Key, Pivotal Points, and a pyramiding trade-plan preset.

## Required Changes

1. Define `Decimal`-only value objects (`MarketKeyState` 6-variant enum, `PivotalPointKind::{Reversal, Continuation}`, `PivotalPoint`).
2. Add `livermore_pyramid` preset to `TradeManager` (`tantra-core/crates/tantra-research/src/trade_manager.rs`):
   - Initial probe tranche (e.g., 25–33% of planned line).
   - Pyramid add-on triggers strictly on favorable price progression.
   - Time-stop (`TimeStop`) after $N$ bars without follow-through, plus pivotal-level hard stop.
3. Add unit & golden-vector tests in `tests/`.

## Verification

- `make prod` and `cargo clippy --workspace --all-targets --profile prod -- -D warnings` pass.
