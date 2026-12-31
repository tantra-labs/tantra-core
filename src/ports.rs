//! Hexagonal port traits (interfaces only, no implementations).
//!
//! `tantra-core` stays zero-I/O (`AGENTS.md` §2.5): these traits are abstract
//! contracts, not implementations. Real market-data connectors, execution
//! gateways, and position sizers live in downstream crates or default pure kernels,
//! injected as `Arc<dyn Trait>` per `AGENTS.md` §2.1. Every trait here is
//! object-safe for exactly that reason.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use crate::instrument::{Instrument, InstrumentKind, VenueOrderId};
use crate::market::{Bar, DepthLevel, Tick};
use crate::order::{FeeBreakdown, ModifyRequest, OrderAck, OrderRequest, OrderSide};
use crate::signal::{PositionIntent, Timeframe};
use crate::sizing::{PositionSizingRequest, PositionSizingResult, RiskBudget, SizingMethod};
use crate::types::{InstrumentId, Money, Price, Quantity};

pub use crate::calendar::{SessionWindow, TradingCalendar};

/// Coarse operational classification of a [`PortError`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PortErrorKind {
    /// Transient failure; safe to retry with backoff.
    Retryable,
    /// Permanent failure for this request; retrying the same request will fail again.
    Permanent,
    /// Capability is unimplemented, unconfigured, or gated upstream (carries a gap reference).
    Unavailable,
}

/// Errors a port implementation can return.
#[derive(Debug, Clone, PartialEq, Eq, Error, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum PortError {
    /// The underlying connection could not be established or was lost.
    #[error("connection failed: {0}")]
    ConnectionFailed(String),
    /// The operation did not complete in time.
    #[error("operation timed out")]
    Timeout,
    /// The requested resource does not exist.
    #[error("not found: {0}")]
    NotFound(String),
    /// The operation is not supported by this implementation.
    #[error("unsupported: {0}")]
    Unsupported(String),
    /// Calculation or validation failure in port adapter.
    #[error("calculation failed: {0}")]
    CalculationFailed(String),
    /// An adapter-internal failure that is not a connection fault (I/O, decoding, storage).
    #[error("internal: {0}")]
    Internal(String),
    /// Capability is unavailable or not yet wired (paired with a tracked gap document).
    #[error("capability '{capability}' unavailable (see {gap_ref})")]
    Unavailable {
        /// Identifier of the unavailable capability.
        capability: &'static str,
        /// Reference to the gap or plan document tracking closure.
        gap_ref: &'static str,
    },
}

impl PortError {
    /// Construct an explicit unavailability error referencing the tracking gap document.
    #[must_use]
    pub const fn unavailable(capability: &'static str, gap_ref: &'static str) -> Self {
        Self::Unavailable {
            capability,
            gap_ref,
        }
    }

    /// Operational error class (`Retryable`, `Permanent`, or `Unavailable`).
    #[must_use]
    pub const fn kind(&self) -> PortErrorKind {
        match self {
            Self::ConnectionFailed(_) | Self::Timeout => PortErrorKind::Retryable,
            Self::NotFound(_)
            | Self::Unsupported(_)
            | Self::CalculationFailed(_)
            | Self::Internal(_) => PortErrorKind::Permanent,
            Self::Unavailable { .. } => PortErrorKind::Unavailable,
        }
    }

    /// Whether a caller can safely retry the failed port operation.
    #[must_use]
    pub const fn is_retryable(&self) -> bool {
        matches!(self.kind(), PortErrorKind::Retryable)
    }
}

/// Result type for port operations.
pub type PortResult<T> = Result<T, PortError>;

/// Connection status of a market-data connector.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum ConnectorState {
    /// Not connected.
    Disconnected,
    /// Connection in progress.
    Connecting,
    /// Connected and healthy.
    Connected,
    /// Connected but degraded.
    Degraded {
        /// Why it's degraded.
        reason: String,
    },
}

/// A request for historical bars.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct BarRequest {
    /// The instrument to fetch bars for.
    pub instrument: InstrumentId,
    /// Bar interval.
    pub timeframe: Timeframe,
    /// Start of the window, inclusive.
    pub from: DateTime<Utc>,
    /// End of the window, inclusive.
    pub to: DateTime<Utc>,
}

/// A request for historical ticks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TickRequest {
    /// The instrument to fetch ticks for.
    pub instrument: InstrumentId,
    /// Start of the window, inclusive.
    pub from: DateTime<Utc>,
    /// End of the window, inclusive.
    pub to: DateTime<Utc>,
}

/// Parameters for a live market-data subscription.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SubscriptionParams {
    /// Instruments to subscribe to.
    pub instruments: Vec<InstrumentId>,
    /// Whether full market depth (L2) is wanted, not just top-of-book.
    pub depth: bool,
}

/// An instrument's reference data as of a specific date — corporate
/// actions and expiry rollovers change an instrument's metadata over time,
/// so lookups are always dated.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DatedInstrument {
    /// The instrument record.
    pub instrument: Instrument,
    /// The date this record is valid as of.
    pub as_of: DateTime<Utc>,
}

/// An event pushed by a [`MarketDataConnector`] to its subscribers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[allow(clippy::large_enum_variant)] // Tick carries optional SessionStats inline; boxing would break the public wire/API shape.
pub enum MarketEvent {
    /// A tick (LTP, quote, or depth).
    Tick(Tick),
    /// A completed bar.
    Bar(Bar),
    /// The connector's own connection state changed.
    ConnectorStateChanged(ConnectorState),
}

/// Reads historical bars.
pub trait BarReader {
    /// Fetch bars matching the request.
    fn read_bars(&self, req: &BarRequest) -> PortResult<Vec<Bar>>;
}

/// Reads historical ticks.
pub trait TickReader {
    /// Fetch ticks matching the request.
    fn read_ticks(&self, req: &TickRequest) -> PortResult<Vec<Tick>>;
}

/// Reads the latest quote for an instrument.
pub trait QuoteReader {
    /// Fetch the most recent quote tick.
    fn latest_quote(&self, instrument: &InstrumentId) -> PortResult<Tick>;
}

/// Reads current market depth for an instrument.
pub trait DepthReader {
    /// Fetch the current depth book.
    fn depth(&self, instrument: &InstrumentId) -> PortResult<Vec<DepthLevel>>;
}

/// A live market-data connection (broker WebSocket, replay feed, etc).
pub trait MarketDataConnector {
    /// Current connection state.
    fn state(&self) -> ConnectorState;
    /// Subscribe to the given instruments.
    fn subscribe(&mut self, params: &SubscriptionParams) -> PortResult<()>;
    /// Drain whatever market events have arrived since the last poll.
    fn poll(&mut self) -> PortResult<Vec<MarketEvent>>;
}

/// Order execution against a broker or simulator.
pub trait ExecutionGateway {
    /// Submit a new order.
    fn submit(&mut self, req: &OrderRequest) -> PortResult<OrderAck>;
    /// Cancel an existing order by broker/venue order ID.
    fn cancel(&mut self, order_id: &VenueOrderId) -> PortResult<()>;
    /// Modify an existing order.
    fn modify(&mut self, req: &ModifyRequest) -> PortResult<OrderAck>;
}

/// Injected time source; domain crates never read the wall clock (plan 0026 Phase 1.2).
pub trait Clock: Send + Sync {
    /// Current UTC instant.
    fn now(&self) -> DateTime<Utc>;
}

/// Opaque keyed session persistence (e.g. broker tokens, agent sessions). Payload bytes are caller-encoded; the
/// port never interprets them. Sync with short critical sections; async adapters wrap it at L3.
pub trait SessionStorePort: Send + Sync {
    /// Load the payload stored under `namespace`/`key`, if any.
    fn load(&self, namespace: &str, key: &str) -> PortResult<Option<Vec<u8>>>;
    /// Store `payload` under `namespace`/`key`, overwriting any existing value.
    fn save(&self, namespace: &str, key: &str, payload: &[u8]) -> PortResult<()>;
    /// Remove the entry under `namespace`/`key`; a missing key is `Ok`.
    fn clear(&self, namespace: &str, key: &str) -> PortResult<()>;
}

/// Broker-order-id -> client-order-id correlation.
pub trait OrderCorrelationPort: Send + Sync {
    /// Record the correlation for `account`; overwrites any existing mapping.
    fn record(&self, account: &str, broker_order_id: &str, client_order_id: Uuid)
    -> PortResult<()>;
    /// Resolve the client order id for a broker order id, if known.
    fn resolve(&self, account: &str, broker_order_id: &str) -> PortResult<Option<Uuid>>;
    /// Remove the correlation; an absent mapping is `Ok`.
    fn remove(&self, account: &str, broker_order_id: &str) -> PortResult<()>;
}

/// Shared-reference order execution (object-safe for `Arc<dyn ExecutionPort>`); complements the `&mut self` ExecutionGateway.
pub trait ExecutionPort: Send + Sync {
    /// Submit a new order.
    fn submit(&self, req: &OrderRequest) -> PortResult<OrderAck>;
    /// Cancel an existing order by broker/venue order ID.
    fn cancel(&self, order_id: &VenueOrderId) -> PortResult<()>;
    /// Modify an existing order.
    fn modify(&self, req: &ModifyRequest) -> PortResult<OrderAck>;
}

/// Shared-reference read-side market data.
pub trait MarketDataPort: Send + Sync {
    /// Read historical bars.
    fn read_bars(&self, req: &BarRequest) -> PortResult<Vec<Bar>>;
    /// Latest quote for an instrument.
    fn latest_quote(&self, instrument: &InstrumentId) -> PortResult<Tick>;
    /// Current market depth for an instrument.
    fn depth(&self, instrument: &InstrumentId) -> PortResult<Vec<DepthLevel>>;
}

/// Shared-reference live subscription control.
pub trait SubscriptionPort: Send + Sync {
    /// Current connector state.
    fn state(&self) -> ConnectorState;
    /// Subscribe using the given parameters.
    fn subscribe(&self, params: &SubscriptionParams) -> PortResult<()>;
}

/// Hexagonal port for dynamic position sizing.
///
/// Decouples signal generation from sizing algorithms. Object-safe for
/// `Arc<dyn PositionSizer>` dependency injection with zero I/O and zero floats.
/// Concrete sizing adapters (backed by [`crate::sizing::calculate_position_size`]
/// or richer, credit-aware kernels) live in downstream bounded contexts, not in
/// the Shared Kernel — the kernel owns the grammar (`SizingMethod`,
/// [`crate::sizing::RiskBudget`]) and pure math, never runnable plugs.
pub trait PositionSizer: Send + Sync {
    /// Calculate position sizing from request parameters.
    fn calculate_size(
        &self,
        request: &PositionSizingRequest,
    ) -> Result<PositionSizingResult, PortError>;

    /// Calculate position sizing directly from a [`PositionIntent`].
    fn calculate_size_for_intent(
        &self,
        intent: &PositionIntent,
        entry_price: Price,
        account_equity: Money,
        risk_budget: RiskBudget,
        sizing_method: SizingMethod,
    ) -> Result<PositionSizingResult, PortError> {
        let request = PositionSizingRequest::from_intent(
            intent,
            entry_price,
            account_equity,
            risk_budget,
            sizing_method,
        );
        self.calculate_size(&request)
    }
}

/// Product/segment that drives Indian statutory charge rates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FeeProduct {
    /// Cash-segment delivery (CNC).
    Delivery,
    /// Intraday square-off (MIS).
    Intraday,
    /// Carry-forward derivatives (NRML).
    Carryforward,
}

/// Commodity sub-class for MCX fee schedules (tantra-core plan 0008).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CommodityClass {
    /// Notified agricultural commodity derivatives on MCX: exempt from CTT (0%), SEBI turnover fee ₹1/crore (1e-7), and MCX agri futures exchange rate 0.00175% (₹1.75/lakh, MCX/F&A/631/2024 agri slab).
    Agri,
    /// Non-agricultural commodities (bullion, energy, base metals; conservative default).
    #[default]
    NonAgri,
}

/// One leg to cost: instrument, kind, side, price, quantity, product.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FeeEstimateRequest {
    /// Instrument being traded.
    pub instrument: InstrumentId,
    /// Kind of the instrument (equity, future, option, index).
    pub instrument_kind: InstrumentKind,
    /// Side of the leg.
    pub side: OrderSide,
    /// Execution price of the leg.
    pub price: Price,
    /// Quantity of the leg.
    pub quantity: Quantity,
    /// Product/segment driving statutory rates.
    pub product: FeeProduct,
    /// Commodity sub-class for MCX legs; `None` means the schedule's default
    /// ([`CommodityClass::NonAgri`]). Ignored for non-commodity instruments.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commodity_class: Option<CommodityClass>,
}

/// Pure, object-safe statutory fee estimation port.
///
/// Implemented once in L2 `tantra-market-compute` (tantra-market gap 0017);
/// L1/L3/L5 depend only on this port (tantra-core gap 0012).
pub trait FeeSchedulePort: Send + Sync {
    /// Stable identifier of the fee schedule (e.g. `"zerodha-2026-10"`),
    /// recorded in `VerificationReceipt::fee_schedule_id`.
    fn schedule_id(&self) -> &str;

    /// Estimates the statutory and brokerage charges for one leg.
    fn estimate_order_fees(&self, request: &FeeEstimateRequest) -> PortResult<FeeBreakdown>;

    /// Entry fees plus exit fees for the same leg on the opposite side at
    /// `exit_price`.
    fn estimate_round_trip_fees(
        &self,
        entry: &FeeEstimateRequest,
        exit_price: Price,
    ) -> PortResult<FeeBreakdown> {
        let entry_fees = self.estimate_order_fees(entry)?;
        let exit = FeeEstimateRequest {
            side: entry.side.opposite(),
            price: exit_price,
            ..entry.clone()
        };
        let exit_fees = self.estimate_order_fees(&exit)?;
        entry_fees
            .checked_add(&exit_fees)
            .map_err(|e| PortError::CalculationFailed(e.to_string()))
    }
}

/// Pre-trade margin quotes (core gap 0024).
pub trait MarginPort: Send + Sync {
    /// Margin required for a single order.
    fn order_margin(&self, req: &OrderRequest) -> PortResult<crate::conditional::MarginBreakdown>;
    /// Margin required for a basket, optionally netted against open positions.
    fn basket_margin(
        &self,
        reqs: &[OrderRequest],
        include_positions: bool,
    ) -> PortResult<crate::conditional::MarginBreakdown>;
}

/// Good-till-triggered order management (core gap 0024).
pub trait GttPort: Send + Sync {
    /// Place a GTT.
    fn place_gtt(
        &self,
        spec: &crate::conditional::GttOrderSpec,
    ) -> PortResult<crate::instrument::VenueOrderId>;
    /// Replace the spec of an existing GTT.
    fn modify_gtt(
        &self,
        id: &crate::instrument::VenueOrderId,
        spec: &crate::conditional::GttOrderSpec,
    ) -> PortResult<()>;
    /// Cancel a GTT.
    fn cancel_gtt(&self, id: &crate::instrument::VenueOrderId) -> PortResult<()>;
    /// List GTTs.
    fn list_gtt(&self) -> PortResult<Vec<crate::conditional::GttOrder>>;
}

/// Account-book operations (core gap 0024).
pub trait AccountBookPort: Send + Sync {
    /// Convert a position between products.
    fn convert_position(&self, req: &crate::conditional::PositionConvertRequest) -> PortResult<()>;
}
