//! # व्यापार・核 tantra-core
//!
//! Shared-kernel canonical types for the Tantra Indian equities trading platform.
//!
//! The kernel is deliberately slim: it owns only the ubiquitous language —
//! value objects, aggregate IDs, wire contracts, the closed [`Decision`]
//! grammar, and [`DomainEvent`]s. Bounded contexts own everything else.
//!
//! Provides:
//! - Canonical strongly-typed aggregate IDs ([`ClientOrderId`], [`AlgoId`], [`AccountId`], [`TransactionId`])
//! - Canonical [`Exchange`] and [`InstrumentId`], covering NSE, BSE, NFO, MCX, and CDS
//! - Market-agnostic classification value objects ([`Sector`], [`Industry`], [`IndexId`], [`MarketCapBucket`])
//! - Exact decimal financial math ([`Price`], [`Quantity`], [`Money`])
//! - Canonical market data [`Tick`], [`DepthLevel`], [`Bar`]
//! - Canonical [`OrderRequest`], [`OrderAck`], [`FillReport`]
//! - Safe, closed, strictly-validated AI [`Decision`]
//! - Scrip-wise [`PriceBand`] limits for Indian market microstructure
//! - Canonical dynamic position sizing grammar ([`SizingMethod`], [`RiskBudget`], [`PositionSizingRequest`], [`PositionSizingResult`])
//! - Statistical overfitting & tail-risk validation gates (`analytics::ValidationBlock` — DSR, PBO, walk-forward, holdout, block-bootstrap Monte Carlo, cost stress)
//! - Recurring cash-flow schedule and options capital-suitability contracts ([`CashFlowSchedule`], [`OptionsCapitalCheck`])
//! - Tactical DDD first-class aggregate events ([`DomainEvent`])
//! - Redacted, zeroize-on-drop [`SecretString`] for credentials and tokens
//! - Zero-dependency W3C distributed trace context carrier ([`TraceContext`])
//! - Abstract exchange trading calendar port ([`TradingCalendar`])
//! - EE+ intraday level map, options positioning & gamma, order blocks, and
//!   strategy signals/positioning ([`LevelMap`], [`OptionChainSnapshot`],
//!   [`GammaExposure`], [`OrderBlock`], [`StrategySignal`], [`PositionIntent`])

pub mod analytics;
pub mod artifact;
pub mod calendar;
pub mod cashflow;
pub mod chart_pattern;
pub mod classification;
pub mod conditional;
pub mod corporate_action;
pub mod decimal_wire;
pub mod decision;
pub mod deployment;
pub mod egress;
pub mod error;
pub mod events;
pub mod extension;
pub mod freshness;
pub mod ids;
pub mod india_charges;
pub mod instrument;
pub mod levels;
pub mod market;
pub mod options;
pub mod options_suitability;
pub mod order;
pub mod order_blocks;
pub mod order_variety;
pub mod performance;
pub mod portfolio;
pub mod ports;
pub mod product;
pub mod projection;
pub mod quant;
pub mod schema;
pub mod secret;
pub mod session;
pub mod settings;
pub mod signal;
pub mod signals;
pub mod sizing;
pub mod types;
pub mod wire;

pub use analytics::{
    ValidationBlock,
    cost_stress::{CostStressConfig, CostStressResult, compute_cost_stress},
    distribution::{SplitMix64, norm_inv},
    dsr::{DsrConfig, DsrResult, compute_dsr, expected_max_sharpe},
    holdout::{HoldoutConfig, HoldoutResult, compute_holdout},
    monte_carlo::{MonteCarloConfig, MonteCarloResult, run_block_bootstrap},
    pbo::{PboConfig, PboResult, compute_pbo},
    walk_forward::{WalkForwardConfig, WalkForwardResult, compute_walk_forward},
};
pub use artifact::{
    ActionProposalBlock, ArtifactBlock, ArtifactBlockKind, BasketExecutionReadiness,
    BasketExecutionReadinessParts, BasketExecutionSequence, BasketLeg, BasketLegParts, ChartMarker,
    ChartMarkerParts, ChartOverlayBlock, ChartOverlayBlockParts, DataGridBlock, DataGridBlockParts,
    GridColumn, GridColumnType, IndexChurnAction, MAX_BASKET_LEGS, MAX_GRID_CELL_CHARS,
    MAX_GRID_ROWS, MarkerShape, Metric, MetricFormat, MetricStripBlock, MetricStripBlockParts,
    OrderBasketProposal, OrderBasketProposalParts, OverlaySeries, OverlaySeriesParts, SeriesPoint,
};
pub use calendar::{SessionKind, SessionWindow, TradingCalendar};
pub use cashflow::{
    CashFlowEvent, CashFlowKind, CashFlowSchedule, CashFlowScheduleParts, ContributionCadence,
    ContributionSizing, MAX_INSTALLMENTS, MAX_ROLL_FORWARD_DAYS,
};
pub use chart_pattern::{
    ChartPattern, MAX_PATTERN_QUALITY, PatternKind, PatternPivot, PatternStage,
};
pub use classification::{IndexId, Industry, MarketCapBucket, Sector};
pub use conditional::{
    GttLeg, GttOrder, GttOrderSpec, GttStatus, GttTriggerKind, MarginBreakdown,
    PositionConvertRequest, SmartOrderSpec, SuperOrderSpec,
};
pub use corporate_action::CorporateAction;
pub use decision::Decision;
pub use deployment::{
    BaseContribution, CapitalDeploymentPolicy, CapitalDeploymentPolicyParts, DeploymentBudget,
    DeploymentMode, DipMetric, DipTriggerSpec, DipTriggerSpecParts, DryPowderReserve, FactorKey,
    MAX_DIP_TIERS, TargetWeight, TrancheSize, TriggerDirection, WeightingModelSpec,
};
pub use egress::{EgressCheck, EgressConfig, EgressError};
pub use error::{BarViolation, CoreError, SessionViolation};
pub use events::{DomainEvent, ExecutionEvent, Reason, ReasonGroup, ReasonPolarity, TradingState};
pub use extension::{
    ExtensionId, ExtensionKind, ExtensionManifest, ExtensionManifestParts, MAX_EXTENSION_PARAMS,
    ParamFieldSpec, ParamFieldSpecParts, ParamKey, ParamType,
};
pub use freshness::{FreshnessPolicy, FreshnessReport, MarkFreshness, trading_sessions_between};
pub use ids::{AccountId, AlgoId, ClientOrderId, LotId, TransactionId};
pub use instrument::{
    BrokerSymbolRef, DatasetId, Instrument, InstrumentKind, InstrumentProfile, LotUnitMode,
    OptionType, PositionSide, TradeId, VenueOrderId,
};
pub use levels::{Level, LevelId, LevelKind, LevelMap, LevelSide};
pub use market::{Bar, DepthLevel, SessionStats, Tick};
pub use options::{
    GammaExposure, OptionChainSnapshot, StrikeGamma, StrikePositioning, gamma_flip_strike,
};
pub use options_suitability::{
    OptionsCapitalCheck, OptionsCapitalCheckParts, SuitabilityReason, SuitabilityReasonCode,
    SuitabilityVerdict,
};
pub use order::{
    CancelRequest, FeeBreakdown, FillReport, ModifyRequest, OrderAck, OrderEvent, OrderEventKind,
    OrderRequest, OrderSide, OrderStatus, OrderType, RejectReason, TimeInForce,
};
pub use order_blocks::OrderBlock;
pub use order_variety::{OrderLeg, OrderVariety};
pub use performance::{EquitySummary, PerformanceSummary, TradeSummary};
pub use portfolio::{
    DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS, LotClassification, MatchedLot, PortfolioAccount,
    PortfolioGreeks, PortfolioHolding, PortfolioMode, PortfolioPosition, PortfolioSnapshot,
    PortfolioSource, PortfolioTotals, PositionRecord, TaxLot,
};
pub use ports::{
    AccountBookPort, BarReader, BarRequest, Clock, CommodityClass, ConnectorState, DatedInstrument,
    DepthReader, ExecutionGateway, ExecutionPort, FeeEstimateRequest, FeeProduct, FeeSchedulePort,
    GttPort, MarginPort, MarketDataConnector, MarketDataPort, MarketEvent, OrderCorrelationPort,
    PortError, PortErrorKind, PortResult, PositionSizer, QuoteReader, SessionStorePort,
    SubscriptionParams, SubscriptionPort, TickReader, TickRequest,
};
pub use product::Product;
pub use projection::{
    CenterLayoutMode, CenterPaneSpec, CenterPaneSpecParts, MAX_CENTER_PANES, MAX_RIGHT_TABS,
    MAX_SCREENER_FILTERS, MAX_UNIVERSE_EXPR_DEPTH, NativePanelHydration, RightColumnMode,
    RightDockTabKind, RightDockTabSpec, RightDockTabSpecParts, RightFocusPolicy,
    RightInspectorSpec, RightInspectorSpecParts, ScreenerFilterOp, ScreenerFilterRule,
    ScreenerFilterRuleParts, ScreenerQuerySpec, ScreenerQuerySpecParts, UniverseExpr,
    WorkspaceProjection, WorkspaceProjectionParts,
};
pub use quant::{
    QuantError, QuantSeries, beta, correlation, ewma_volatility, historical_cvar, historical_var,
    log_returns, max_drawdown, realized_volatility, rolling_mean, rolling_stdev, sharpe_ratio,
    simple_returns, sortino_ratio, tracking_error,
};
pub use secret::SecretString;
pub use session::{
    HolderId, LeaseError, LeaseGrant, SessionKey, SessionLease, run_session_lease_contract,
};
pub use signal::{
    PartialLadderSpec, PartialTranche, PositionIntent, Signal, SignalDirection, SignalHorizon,
    SignalKind, SignalScanRequest, SignalScanResponse, StopEdgeKind, StopInvalidationMode,
    StrategySignal, Timeframe,
};
pub use sizing::{
    PositionSizingRequest, PositionSizingResult, RiskBudget, SizingMethod, calculate_position_size,
};
pub use types::{
    CountryCode, Currency, Exchange, InstrumentId, MinorUnit, Money, Price, PriceBand, Quantity,
};
pub use wire::{DataQuality, Provenance, TraceContext, WireEnvelope};

/// Version of the JSON wire contract, owned here because this crate owns the
/// wire types.
///
/// The generated JSON Schema, the OpenAPI document, the MCP tool schemas and
/// the Python stubs all carry it; a change to any wire type bumps it.
///
/// v6: added instrument master data, portfolio snapshots, signals, the
/// screener, cross-subsystem domain events, and the `ports` module —
/// the real home for symbols that used to live in the now-empty
/// `tantra-ledger-{entities,messages,ports}` marker crates.
///
/// v7: added `FillReport::fee`/`fee_breakdown` (`FeeBreakdown`) — the
/// contract for per-fill transaction costs; the statutory calculation
/// itself lives in `tantra-market-compute::finance::india::costs`.
///
/// v8: added dynamic position sizing contracts (`SizingMethod`, `RiskBudget`,
/// `PositionSizingRequest`, `PositionSizingResult`, `PositionSizer`), enriched
/// `Signal` with execution/stop levels, first-class tactical `DomainEvent`
/// aggregate envelope, and W3C `TraceContext` distributed observability carrier.
///
/// v9: added the EE+ intraday level map (`Level`, `LevelMap`, `LevelKind`,
/// `LevelSide`, `LevelId`), options positioning & gamma (`OptionChainSnapshot`,
/// `StrikePositioning`, `StrikeGamma`, `GammaExposure` with the gamma flip),
/// order blocks (`OrderBlock`), and EE+ strategy signals / position intents
/// (`StrategySignal`, `SignalKind`, `PositionIntent`). Stop/trail rules are
/// deliberately excluded (delegated to the `TradePlan` slice, plan 0005).
///
/// v10: added the EE+ trade-planner wire contracts: the trade-plan/spec
/// grammar (`EntryRule`, `StopRule`, `TrailRule`, `MaKind`,
/// `BreakevenTrigger`, `TimeStop`, `TrailSpec`, `TargetTrigger`, `TargetLeg`,
/// `TargetLadder`, `SizingSpec`, `TradePlanSpec`, `PlanSubject`,
/// `PlannerInputs`, `PlannedTarget`, `TradePlan`, `PlanError`, `TradePlanner`),
/// chart patterns (`ChartPattern`, `PatternKind`, `PatternStage`,
/// `PatternPivot`), and the `RiskBudget` weight/ADV caps plus
/// `PositionSizingRequest::adv20` liquidity extension.
///
/// Migration note (Tier 0, `honba-core` → `tantra-core`, still wire-compatible
/// with v8): added the canonical aggregate IDs module (`ids`), `Exchange::{Nfo,
/// Cds}` variants, hardened `Price`/`Quantity` deserialization to reject
/// negative values at the serde boundary, and (Plan 0004) added slim
/// classification VOs (`Sector`, `Industry`, `IndexId`, `MarketCapBucket`)
/// plus the converged recursive Screener DSL with deserialization shims so
/// all v8 flat screener payloads continue to deserialize unchanged.
///
/// v11: added optional `PriceBand::as_of` publication stamp (omitted when
/// absent) so fail-closed risk gates can refuse stale reference data
/// (tantra-risk gap 0006).
///
/// v12: added the verifiable research dossier (`ResearchDossier`,
/// `VerificationReceipt`, `PortfolioImpactDelta`, `CandidateTradeSpec`,
/// `PayoffCurveSpec`, `CashFlowProjectionSummary`; gap 0011),
/// `CashFlowSchedule`/`ContributionCadence`/`CashFlowEvent`,
/// `OptionsCapitalCheck`/`SuitabilityVerdict`, `FeeEstimateRequest`/`FeeProduct`
/// for `FeeSchedulePort` (gap 0012), and `JsonSchema` on `ValidationBlock` and
/// its gate results (plan 0007). v13: canonical `Decimal` wire format
/// (`decimal_wire`, gap 0010): normalised strings, integers/scientific accepted,
/// floats rejected; schema drops the `Decimal` regex `pattern`.
///
/// v14: registered `Product`, `TaxLot`, `MatchedLot` and `PositionRecord` in
/// the generated wire schema (additive; they already derived `JsonSchema`).
///
/// v17: additive optional dossier display fields (gap 0013):
/// `InstrumentWeight`, `ProjectionPoint`, per-instrument impact weights,
/// candidate `validation`/`marginal_risk_contribution`, cash-flow `path`/`twrr`/
/// `benchmark_xirr`, and options lot/SPAN/exposure margin split.
///
/// v18: cash-flow schedule basket-lot sizing (`ContributionSizing`), extended
/// cadences, installment/contribution-end caps, `rebalance_after_sip` (gap 0014).
///
/// v19: additive `LotClassification` lot-classification wire type (gap 0015).
///
/// v20: additive `PerformanceSummary` / `TradeSummary` / `EquitySummary` wire DTOs (plan 0026 Phase 0.2).
///
/// v21: trade_plan/screener/dossier moved to tantra-research (plan 0026 Phase 1.1); their schemas are no longer part of tantra-core's domain schema.
///
/// v22: `TaxLot.cost_basis` (optional on the wire), `Decision::PlaceOrder.instrument` (replaces `symbol`, legacy key still read), `AlgoId`-typed decision algo ids, `FeeEstimateRequest.commodity_class`/`CommodityClass` (plan 0008).
///
/// v23: `OrderRequest.product` and `FillReport.product` (default delivery when absent; plan 0009).
///
/// v24: consolidated DDD signal, trade-intent, and stop-invalidation contracts in `signal.rs`
/// (`StopInvalidationMode`, `StopEdgeKind`, `PartialTranche`, `PartialLadderSpec`, enriched
/// `PositionIntent`, `StrategySignal::generated_by`, `PositionSizingRequest::stop_invalidation`;
/// gap 0019).
///
/// v30: `PortError::Internal` (adapter-internal I/O/decode failure; tantra-market gap 0029 item 1).
///
/// v31: `FreshnessPolicy`/`MarkFreshness`/`FreshnessReport`, `CapitalDeploymentPolicy`/`DipTriggerSpec`/`DipMetric`/`WeightingModelSpec` (gap 0026 items 1-2).
/// v32: `ExtensionManifest`/`ExtensionKind`/`ParamFieldSpec`, `ArtifactBlock` (data_grid/chart_overlay/metric_strip/action_proposal), `OrderBasketProposal`, `WeightingModelSpec::extension` (gap 0026 item 3).
/// v33: `WorkspaceProjection`/`UniverseExpr`/`ScreenerQuerySpec`, `IndexChurnAction`/`BasketExecutionSequence`/`BasketExecutionReadiness`, single-leg per-symbol basket netting (gap 0027).
///
/// # Bump policy
///
/// Bump on ANY wire-visible change (new field, new variant, new type, ...).
/// Within the supported window (see [`MIN_SUPPORTED_SCHEMA_VERSION`]) only
/// additive changes are allowed; this is enforced by
/// `tests/schema_compat_recursive.rs`, which diffs every frozen snapshot in
/// `schema/compatibility/` against the current generated schema. Run
/// `make schema-freeze` after every bump to freeze the new snapshot.
pub const SCHEMA_VERSION: u32 = 33;

/// Oldest wire schema version this crate still accepts: the support window is
/// N-2 (current version and the two preceding ones).
pub const MIN_SUPPORTED_SCHEMA_VERSION: u32 = SCHEMA_VERSION - 2;

/// Canonical REST endpoint surface version (`/api/v2`).
pub const REST_API_VERSION: &str = "v2";

// Re-export foundational external crates for version consistency
pub use chrono;
pub use india_charges::{segments, statutory};
pub use rust_decimal;
pub use uuid;
