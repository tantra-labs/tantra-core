# HANDOFF — tantra-core

**Status**: Tier 0 complete; plan 0001 + analytics gates merged. Docs rewritten
this change.

## Phase / Slice Status
- **Tier 0 (COMPLETE)**: Shared Kernel implemented (migration + plan 0001 +
  analytics gates). Modules: `types`, `ids`, `error`, `instrument`, `market`,
  `order`, `decision`, `events`, `wire`, `calendar`, `portfolio`, `screener`,
  `signal`, `ports`, `sizing`, `quant`, `analytics/`. `schema/` golden +
  compatibility vectors. `cargo test --profile prod` green.
- **Docs (COMPLETE, this change)**: `docs/roadmap/` dismantled. Completed
  milestones folded into `docs/design/` (architecture status + module
  references); only remaining item (call-site consolidation) stays as gap 0001
  tracked by plan 0002. Added `code-ids.md` and `code-wire-contracts.md` so
  every module in `src/` maps to a design doc. Corrected `code-events.md`
  (`OrderEventKind` = Acked/Filled/Rejected/Cancelled; `TraceContext` does
  derive serde + JsonSchema) and `code-decision.md` (`validate()` requires
  `algo_id` on `CancelOrder` too).

## Decisions & Discoveries
- Zero-floats: `rust_decimal` `maths` feature keeps `ln`/`sqrt` pure `Decimal`
  (no `f64` intermediates, even in `quant.rs`).
- Zero-I/O purity + zero inline tests in `src/` verified.
- Wire contracts: `SCHEMA_VERSION = 12` (N-2 window), `REST_API_VERSION = "v2"`
  (`API_VERSION = "v1"` legacy alias); `schema/domain/domain_schema.json` is
  generated (`make schema`), never hand-edited; freeze on every bump (`make schema-freeze`).
- Gap 0001 + plan 0002 closed 2026-11-14: the Phase A audit found **no 1:1 delegation
  sites** (`tantra-market-indicators` streaming f64, `tantra-agent-analytics` statistical
  f64 vs `tantra_core::quant` batch Decimal); verdict + matrix in `code-quant.md`. Delegation
  remains a revisit-on-future-consumer item, not a rewrite.

## Immediate Next Step
- Plan 0007 (gaps 0011/0012, `f09f7ef`) landed: `ResearchDossier`/`VerificationReceipt`,
  `CashFlowSchedule`, `OptionsCapitalCheck`, `FeeSchedulePort`, schema v12. Downstream
  consumers (root plan 0024 Phase 1+): tantra-market gap 0017 implements `FeeSchedulePort`;
  tantra-ffi gap 0012 regenerates wheel schema for v12. Remaining open core gaps:
  0006, 0007, 0009, 0010 (plan 0006).

## Operating Invariants
- Canonical profile `prod`: `cargo build/check/test --profile prod`.
- Tests in `tests/` parallel to `src/`; no in-file `#[test]` blocks.
- `cargo fmt --check`, `cargo clippy --workspace --all-targets --profile prod -- -D warnings`, `cargo test --workspace --profile prod` green.
- Docs reflect the actual source tree (`docs/design/` per module; `docs/gaps/`
  per stub; `docs/plans/` per roadmap item).
