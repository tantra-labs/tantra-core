//! # tantra-research
//!
//! Research contracts moved out of the `tantra-core` kernel (plan 0026 Phase 1.1):
//! the EE+ trade planner (`trade_plan`), the recursive screener DSL
//! (`screener`) and the verifiable research dossier (`dossier`).
//! Depends on `tantra-core`; `tantra-core` never depends on this crate.

#![deny(unsafe_code)]

pub mod dossier;
pub mod schema;
pub mod screener;
pub mod trade_manager;
pub mod trade_plan;

pub use dossier::{
    AccumulationFlag, AccumulationKind, CandidateTradeSpec, CashFlowProjectionSummary,
    CashFlowProjectionSummaryParts, DossierId, InstrumentWeight, MarginalCorrelation,
    PayoffCurveSpec, PayoffCurveSpecParts, PayoffPoint, PortfolioImpactDelta,
    PortfolioImpactDeltaParts, ProjectionPoint, ResearchDossier, ResearchDossierParts,
    SectorWeight, UseCaseKind, VerificationReceipt, VerificationReceiptParts, VerificationStatus,
};
pub use screener::{
    ClassificationFilter, FilterOp, LogicalOp, MetricDefinition, MetricKeySpec, MetricPeriod,
    MetricRef, PredicateValue, RelativeStat, RelativeTo, ScreenerFilterGroup, ScreenerFilterItem,
    ScreenerFilterPredicate, ScreenerRow, ScreenerScanRequest, ScreenerScanResponse, SortSpec,
};
pub use trade_manager::{BarSnapshot, TradeAction, TradeManager, list_presets, preset_spec};
pub use trade_plan::{
    BreakevenTrigger, EntryRule, MAX_EXTENSION_ATR, MaKind, PlanError, PlanSubject, PlannedTarget,
    PlannerInputs, SizingSpec, StopRule, TargetLadder, TargetLeg, TargetTrigger, TimeStop,
    TradePlan, TradePlanSpec, TradePlanner, TrailRule, TrailSpec,
};
