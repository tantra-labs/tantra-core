# Plans Index — `tantra-core`

Per workspace rule `.agents/rules/gap-tracking.md`:
- **Gaps** (`docs/gaps/XXXX-*.md`): individual missing features, stubs, or rule violations.
- **Plans** (`docs/plans/XXXX-*.md`): collections of gaps.
- When implemented, plan documents are cleaned up from `docs/plans/` and recorded in this index.
- Numbering is per-repo, sequential, never reused.

The former `docs/roadmap/` directory has been dismantled into this index: the
completed Tier 0 milestones (value objects, wire contracts, golden vectors,
quant primitives, analytics gates) live in `docs/design/` (architecture + module
references + implementation record); the only remaining roadmap item
(call-site consolidation) is gap 0001, tracked by plan 0002.

## Active Plans

| # | Title | Target Scope | Status |
|---|---|---|---|
| *(none)* | — | — | — |

## Implemented Plans

| # | Title | Target Scope | Implemented In |
|---|---|---|---|
| 0006 | tantra-core design review (2026-11): value-object invariants, wire-schema evolution & canonical types | `tantra-core` | Retired 2026-12-26 (root plan 0027 step 27): gaps 0003–0010 and R3 closed; R1/R4 covered by root plans 0023/0026; R2 covered by core gap 0019; R5 remaining ID newtype invariants + `Isin::try_new` filed as gap `0020`. |
| 0009 | Schema v23: orders and fills carry their product | `tantra-core` + ledger, risk, exec, runtime, agent, ffi, ui | Implemented 2026-12-25 (root plan 0027 step 10): core `6306a71` (v23 frozen); ledger `164a490`, `0825e33`; risk `87cf5c1`; exec `6b4347f` (exec gap 0020 filed: modify sends Delivery); runtime `98144c5`; ffi `07d8348` (product kwarg, getter and `to_dict` key); agent and ui needed no change (constructors only). Runtime gap 0058 keeps the stored-fill product column. Plan doc cleaned up. |
| 0008 | Schema v22: lot cost basis, typed `PlaceOrder`, commodity class in fee requests | `tantra-core` + 8 consumer repos | Implemented 2026-12-24 (root plan 0027 step 9): core `5d0336f` (v22 frozen); consumers: ledger `c7a3fea`, risk `96d8303`, market `58a5688`, agent `f9bd181`, exec `028f4c7`, runtime `ec093ba`, ffi `33d1b6f`, ui `ce23dc6`. Gaps 0017, 0018 closed; market 0019 item 1 done (item 2 stays). Plan doc cleaned up. |
| 0007 | Verifiable Research Dossier, `CashFlowSchedule`, `OptionsCapitalCheck` & `FeeSchedulePort` Wire Contracts | `src/dossier.rs`, `src/cashflow.rs`, `src/options_suitability.rs`, `src/ports.rs`, `src/schema.rs` | Implemented 2026-11-28 (root plan `0024` Phase 0, L0): `f09f7ef` — gaps 0011 + 0012 closed; `SCHEMA_VERSION` v12 frozen with golden corpus. Plan doc cleaned up. |
| 0005 | Trade Planner & Trade Manager (entry/SL/TSL/scale-out/sizing, named presets) | `tantra-core`, `tantra-ledger-oms`, `tantra-runtime-config` | Implemented 2026-11-17 (root plan `0008` P1–P3): **P1** `src/trade_plan.rs` + `src/chart_pattern.rs` + `TradePlanner` + `RiskBudget` weight/ADV (`SCHEMA_VERSION` v10); **P2** `TradeManager` state machine (`tantra-ledger-oms/src/trade_manager.rs`, 15 tests + proptest); **P3** canonical TOML presets (`tantra-runtime-config/src/presets.rs`, 5 tests incl. golden vectors). Downstream P3b/P4–P7 tracked in sibling repos; plan doc cleaned up 2026-11-24. |
| 0003 | Intraday Level-Map, Options-Positioning & Signal Domain Types (Elephant Edge EE+) | `src/levels.rs`, `src/options.rs`, `src/order_blocks.rs`, `src/signals.rs` | Closed 2026-11-17 (T12.1): `LevelKind`/`LevelSide`/`Level`/`LevelMap`/`LevelId`, `OptionChainSnapshot`/`StrikePositioning`/`GammaExposure` + `gamma_flip_strike`, `OrderBlock`, `SignalKind`/`StrategySignal` (→`Signal`)/`PositionIntent`; `SCHEMA_VERSION` v9; tests + golden vectors. Stop/trail live in plan 0005 `src/trade_plan.rs` (reconciliation). |
| 0001 | Canonical Quant Transform Primitives (Returns, Volatility, Rolling Stats) | `src/quant.rs` | `QuantSeries`, `simple_returns`, `log_returns`, `realized_volatility`, `ewma_volatility`, `rolling_mean`, `rolling_stdev`, `sharpe_ratio`, `max_drawdown`, `correlation`, `beta`, `historical_var`, `historical_cvar`, `tracking_error`, and `QuantError` in `src/quant.rs`; exported from `lib.rs`; golden-vector tests in `tests/quant_tests.rs` (33) and property-based invariants in `tests/quant_proptest.rs`; commits `9ce4880` + `43a11f0`. |
| 0002 | Call-Site Consolidation: Delegate Downstream Quant Math to `tantra_core::quant` | `tantra-core`, `tantra-market-indicators`, `tantra-agent-analytics` | Closed 2026-11-14 (Phase A audit): no 1:1 delegation sites — streaming f64 indicators and f64 statistical gates vs batch-Decimal `quant`; Phases B–C not applicable. Verdict + matrix in `docs/design/code-quant.md`; gap 0001 closed. |
| 0004 | Classification Value Objects & Converged Screener Wire Types (`Sector`/`Industry`/`IndexId`/`MarketCapBucket`, recursive Screener DSL) | `src/classification.rs`, `src/screener.rs`, `src/signal.rs`, `tantra-ffi`, `tantra-market`, `tantra-runtime`, `tantra-ui` | 2026-11-17 (root plan `0010` P1 / F1): slim jurisdiction-neutral classification VOs in `src/classification.rs`; converged recursive `Decimal` Screener DSL (`LogicalOp`, 13 `FilterOp` variants, `MetricPeriod`, `MetricKeySpec`, `PredicateValue` rejecting floats/NaN, `ClassificationFilter`, `RelativeTo`, `RelativeStat`, `ScreenerFilterGroup`/`Item`, v8 compat shims) in `src/screener.rs`; expanded `Timeframe::{H2, H4, Month1}` in `src/signal.rs`; `tests/classification_tests.rs` (6), `tests/classification_proptest.rs` (4), `tests/screener_extension_tests.rs` (7); exported in `tantra-ffi-codegen` + aligned Python SDK (`tantra.wire.screener`) + downstream Rust migrations (`tantra-market-indicators`, `tantra-runtime-api`, `tantra-ui`). |
