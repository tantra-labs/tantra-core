//! Canonical order models, state machine statuses, and execution reports.

use crate::error::CoreError;
use crate::ids::{AlgoId, ClientOrderId};
use crate::instrument::VenueOrderId;
use crate::order_variety::{OrderLeg, OrderVariety};
use crate::product::Product;
use crate::types::{InstrumentId, Money, Price, Quantity};
use crate::wire::TraceContext;
use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Order side.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderSide {
    /// Buy order
    Buy,
    /// Sell order
    Sell,
}

impl OrderSide {
    /// Returns the opposite order side.
    pub fn opposite(&self) -> Self {
        match self {
            Self::Buy => Self::Sell,
            Self::Sell => Self::Buy,
        }
    }
}

/// Order type specification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", content = "price", rename_all = "snake_case")]
pub enum OrderType {
    /// Execute immediately at prevailing market price.
    Market,
    /// Execute at specified limit price or better.
    Limit(Price),
    /// Stop-loss order triggered at trigger price.
    StopLoss(Price),
    /// Stop-limit order with separate trigger and limit prices.
    StopLimit {
        /// Trigger price
        trigger: Price,
        /// Limit price
        limit: Price,
    },
}

impl OrderType {
    /// Returns the limit price if this order has a limit component.
    pub fn limit_price(&self) -> Option<Price> {
        match self {
            Self::Limit(p) => Some(*p),
            Self::StopLimit { limit, .. } => Some(*limit),
            _ => None,
        }
    }

    /// Returns the trigger price if this is a stop order.
    pub fn trigger_price(&self) -> Option<Price> {
        match self {
            Self::StopLoss(p) => Some(*p),
            Self::StopLimit { trigger, .. } => Some(*trigger),
            _ => None,
        }
    }
}

/// Time in force.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "UPPERCASE")]
pub enum TimeInForce {
    /// Order valid for the trading day.
    #[default]
    Day,
    /// Immediate or Cancel (unfilled portion is cancelled).
    Ioc,
    /// Good 'Til Cancelled.
    Gtc,
    /// Time-to-live: valid for `minutes` (1..=1440); build via [`TimeInForce::ttl`].
    Ttl {
        /// Lifetime in minutes (1..=1440).
        minutes: u16,
    },
}

impl TimeInForce {
    /// Maximum TTL in minutes (24 hours).
    pub const MAX_TTL_MINUTES: u16 = 1440;

    /// Validated TTL constructor (`minutes` in 1..=1440).
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] when out of range.
    pub fn ttl(minutes: u16) -> Result<Self, CoreError> {
        if minutes == 0 || minutes > Self::MAX_TTL_MINUTES {
            return Err(CoreError::InvalidOrderSpec(format!(
                "ttl minutes must be 1..=1440, got {minutes}"
            )));
        }
        Ok(Self::Ttl { minutes })
    }
}

/// Lifecycle status of an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    /// Order created locally, awaiting transmission.
    PendingNew,
    /// Order acknowledged by broker/exchange.
    New,
    /// Order partially filled.
    PartiallyFilled,
    /// Order completely filled.
    Filled,
    /// Order cancelled by user or algorithm.
    Cancelled,
    /// Order rejected by broker or exchange.
    Rejected,
    /// Order expired at market close or TIF expiration.
    Expired,
}

impl OrderStatus {
    /// Returns true if the order is in a final, terminal state.
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            Self::Filled | Self::Cancelled | Self::Rejected | Self::Expired
        )
    }

    /// Returns true if the order is active and can receive fills or cancellations.
    pub fn is_active(&self) -> bool {
        matches!(self, Self::PendingNew | Self::New | Self::PartiallyFilled)
    }
}

/// Cancel request for an existing order.
///
/// Identify the order by `order_id` (venue) and/or `client_order_id`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CancelRequest {
    /// Instrument to cancel
    pub instrument: InstrumentId,
    /// Venue order id of the order to cancel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_id: Option<VenueOrderId>,
    /// Client order id of the order to cancel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<ClientOrderId>,
    /// Order variety (selects the venue cancel route)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variety: Option<OrderVariety>,
    /// Leg of a multi-leg order to cancel
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leg: Option<OrderLeg>,
    /// Algo ID to cancel (if None, cancel all algos for this instrument)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub algo_id: Option<AlgoId>,
    /// Optional client ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

impl CancelRequest {
    /// Validate: at least one of `order_id` / `client_order_id` is set.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] when neither id is present.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.order_id.is_none() && self.client_order_id.is_none() {
            return Err(CoreError::InvalidOrderSpec(
                "cancel requires order_id or client_order_id".into(),
            ));
        }
        Ok(())
    }
}

/// Modify request for an existing order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ModifyRequest {
    /// Instrument to modify
    pub instrument: InstrumentId,
    /// Venue order id of the order to modify
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_id: Option<VenueOrderId>,
    /// Client order id of the order to modify
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_order_id: Option<ClientOrderId>,
    /// Order variety (selects the venue modify route)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub variety: Option<OrderVariety>,
    /// Leg of a multi-leg order to modify
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leg: Option<OrderLeg>,
    /// New order type
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_order_type: Option<OrderType>,
    /// New limit price if applicable (None leaves price unchanged)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_price: Option<Price>,
    /// New trigger price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_trigger_price: Option<Price>,
    /// New quantity (None leaves quantity unchanged)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_qty: Option<Quantity>,
    /// New disclosed quantity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_disclosed_qty: Option<Quantity>,
    /// New time in force
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_tif: Option<TimeInForce>,
    /// Algo ID associated with the modification
    pub algo_id: AlgoId,
    /// Optional client ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

impl ModifyRequest {
    /// Empty modification for `instrument`; set fields then call [`Self::validate`].
    pub fn new(instrument: InstrumentId, algo_id: AlgoId) -> Self {
        Self {
            instrument,
            order_id: None,
            client_order_id: None,
            variety: None,
            leg: None,
            new_order_type: None,
            new_price: None,
            new_trigger_price: None,
            new_qty: None,
            new_disclosed_qty: None,
            new_tif: None,
            algo_id,
            client_id: None,
        }
    }

    /// Validate identification, presence of a change, algo id and quantities.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] describing the first violation.
    pub fn validate(&self) -> Result<(), CoreError> {
        let bad = |m: &str| Err(CoreError::InvalidOrderSpec(m.into()));
        if self.order_id.is_none() && self.client_order_id.is_none() {
            return bad("modify requires order_id or client_order_id");
        }
        if self.new_order_type.is_none()
            && self.new_price.is_none()
            && self.new_trigger_price.is_none()
            && self.new_qty.is_none()
            && self.new_disclosed_qty.is_none()
            && self.new_tif.is_none()
        {
            return bad("modify requires at least one new_* field");
        }
        if self.algo_id.is_empty() {
            return bad("modify requires a non-empty algo_id");
        }
        if self.new_qty.is_some_and(|q| !q.is_positive()) {
            return bad("new_qty must be > 0");
        }
        if self.new_disclosed_qty.is_some_and(|q| !q.is_positive()) {
            return bad("new_disclosed_qty must be > 0");
        }
        if let (Some(q), Some(d)) = (self.new_qty, self.new_disclosed_qty)
            && d > q
        {
            return bad("new_disclosed_qty must be <= new_qty");
        }
        Ok(())
    }
}

/// Request to place a new order.
///
/// NOTE: In compliance with SEBI's Retail Algo Circular, every order request
/// MUST carry a non-empty `algo_id` uniquely identifying the algorithmic strategy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrderRequest {
    /// Unique client correlation ID
    pub client_order_id: ClientOrderId,
    /// Instrument to trade
    pub instrument: InstrumentId,
    /// Order direction
    pub side: OrderSide,
    /// Pricing instructions
    pub order_type: OrderType,
    /// Quantity to execute
    pub quantity: Quantity,
    /// Validity of the order
    pub tif: TimeInForce,
    /// SEBI-mandated unique algorithm identifier
    pub algo_id: AlgoId,
    /// Optional strategy user tag
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Optional client ID / account ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional correlation ID for tracing across async actor hops
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    /// Optional W3C distributed trace context
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_context: Option<TraceContext>,
    /// Product the order is placed under (plan 0009). Absent on v22 and older
    /// payloads, which read as [`Product::Delivery`].
    #[serde(default = "Product::legacy_default")]
    pub product: Product,
    /// Order variety (structure/route); absent on v25 and older payloads, which read as `Regular` (gap 0024).
    #[serde(default, skip_serializing_if = "is_regular_variety")]
    pub variety: OrderVariety,
    /// Disclosed (iceberg-visible) quantity; must be > 0 and <= `quantity` when set (gap 0024).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disclosed_quantity: Option<Quantity>,
}

fn is_regular_variety(v: &OrderVariety) -> bool {
    *v == OrderVariety::Regular
}

impl OrderRequest {
    /// Validate the disclosed quantity: when set it must be > 0 and <= `quantity`.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] when the disclosed quantity is zero or exceeds `quantity`.
    pub fn validate_disclosed(&self) -> Result<(), CoreError> {
        if let Some(d) = self.disclosed_quantity {
            if d.value().is_zero() {
                return Err(CoreError::InvalidOrderSpec(
                    "disclosed_quantity must be > 0".into(),
                ));
            }
            if d > self.quantity {
                return Err(CoreError::InvalidOrderSpec(
                    "disclosed_quantity must be <= quantity".into(),
                ));
            }
        }
        Ok(())
    }

    /// Create an order request with an explicit `client_order_id`.
    ///
    /// This is the only constructor: callers own id generation (deterministic
    /// UUIDv5 from strategies, or minted at the adapter boundary). L0 never
    /// generates random ids.
    #[allow(clippy::too_many_arguments)]
    pub fn with_id(
        client_order_id: impl Into<ClientOrderId>,
        instrument: InstrumentId,
        side: OrderSide,
        order_type: OrderType,
        quantity: Quantity,
        algo_id: impl Into<AlgoId>,
    ) -> Self {
        let client_order_id = client_order_id.into();
        Self {
            client_order_id,
            instrument,
            side,
            order_type,
            quantity,
            tif: TimeInForce::Day,
            algo_id: algo_id.into(),
            tag: None,
            client_id: None,
            correlation_id: Some(client_order_id.as_uuid()),
            trace_context: None,
            product: Product::Delivery,
            variety: OrderVariety::Regular,
            disclosed_quantity: None,
        }
    }

    /// Set the product the order is placed under (default [`Product::Delivery`]; plan 0009).
    pub fn with_product(mut self, product: Product) -> Self {
        self.product = product;
        self
    }

    /// Attach a client or account ID.
    pub fn with_client_id(mut self, client_id: impl Into<String>) -> Self {
        self.client_id = Some(client_id.into());
        self
    }

    /// Attach an explicit correlation ID.
    pub fn with_correlation_id(mut self, correlation_id: Uuid) -> Self {
        self.correlation_id = Some(correlation_id);
        self
    }

    /// Attach an explicit W3C trace context.
    pub fn with_trace_context(mut self, trace_context: TraceContext) -> Self {
        self.trace_context = Some(trace_context);
        self
    }

    /// Get correlation ID, falling back to client_order_id.
    pub fn correlation_id(&self) -> Uuid {
        self.correlation_id
            .unwrap_or(self.client_order_id.as_uuid())
    }

    /// Get client ID or fallback to "default".
    pub fn client_id_str(&self) -> &str {
        self.client_id.as_deref().unwrap_or("default")
    }
}

/// Acknowledgment of order placement from broker or execution engine.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct OrderAck {
    /// Broker-assigned order ID
    pub order_id: String,
    /// Client-specified correlation ID
    pub client_order_id: ClientOrderId,
    /// Exchange-assigned order ID (if already available)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exchange_order_id: Option<String>,
    /// Current status
    pub status: OrderStatus,
    /// Acknowledgment timestamp
    pub timestamp: DateTime<Utc>,
    /// Distributed trace correlation ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    /// Optional client ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional W3C distributed trace context
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_context: Option<TraceContext>,
}

impl OrderAck {
    /// Create a new order acknowledgement.
    pub fn new(
        order_id: impl Into<String>,
        client_order_id: impl Into<ClientOrderId>,
        status: OrderStatus,
        timestamp: DateTime<Utc>,
    ) -> Self {
        let client_order_id = client_order_id.into();
        Self {
            order_id: order_id.into(),
            client_order_id,
            exchange_order_id: None,
            status,
            timestamp,
            correlation_id: Some(client_order_id.as_uuid()),
            client_id: None,
            trace_context: None,
        }
    }

    /// Attach an explicit W3C trace context.
    pub fn with_trace_context(mut self, trace_context: TraceContext) -> Self {
        self.trace_context = Some(trace_context);
        self
    }

    /// Returns correlation ID or falls back to client_order_id.
    pub fn correlation_id(&self) -> Uuid {
        self.correlation_id
            .unwrap_or(self.client_order_id.as_uuid())
    }

    /// Returns client ID or "default".
    pub fn client_id_str(&self) -> &str {
        self.client_id.as_deref().unwrap_or("default")
    }
}

/// Execution fill report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FillReport {
    /// Unique fill identifier
    pub fill_id: String,
    /// Associated broker order ID
    pub order_id: String,
    /// Associated client correlation ID
    pub client_order_id: ClientOrderId,
    /// Traded instrument
    pub instrument: InstrumentId,
    /// Order side
    pub side: OrderSide,
    /// Exact execution price
    pub price: Price,
    /// Executed quantity
    pub quantity: Quantity,
    /// Associated algorithm ID
    pub algo_id: AlgoId,
    /// Execution timestamp
    pub timestamp: DateTime<Utc>,
    /// Distributed trace correlation ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<Uuid>,
    /// Optional client ID
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
    /// Optional account ID (defaults to "default" if not provided)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    /// Total transaction cost charged on this fill (brokerage, statutory
    /// levies, and exchange charges combined), in the fill's currency.
    ///
    /// Defaults to zero for callers that don't yet have cost data (e.g. a
    /// simulated/paper fill). The statutory calculation itself lives in
    /// `tantra-market` (`tantra-market-compute::finance::india::costs`); this crate only owns
    /// the contract.
    #[serde(default = "Money::zero_inr")]
    pub fee: Money,
    /// Itemized breakdown of [`FillReport::fee`], when the caller has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fee_breakdown: Option<FeeBreakdown>,
    /// Optional W3C distributed trace context
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trace_context: Option<TraceContext>,
    /// Product the fill was booked under (plan 0009). Absent on v22 and older
    /// payloads, which read as [`Product::Delivery`].
    #[serde(default = "Product::legacy_default")]
    pub product: Product,
}

impl FillReport {
    /// Create a new fill report.
    ///
    /// `fee` defaults to zero — use [`FillReport::with_fee`] or
    /// [`FillReport::with_fee_breakdown`] once cost data is available.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        fill_id: impl Into<String>,
        order_id: impl Into<String>,
        client_order_id: impl Into<ClientOrderId>,
        instrument: InstrumentId,
        side: OrderSide,
        price: Price,
        quantity: Quantity,
        algo_id: impl Into<AlgoId>,
        timestamp: DateTime<Utc>,
        account_id: impl Into<String>,
    ) -> Self {
        let client_order_id = client_order_id.into();
        Self {
            fill_id: fill_id.into(),
            order_id: order_id.into(),
            client_order_id,
            instrument,
            side,
            price,
            quantity,
            algo_id: algo_id.into(),
            timestamp,
            correlation_id: Some(client_order_id.as_uuid()),
            client_id: None,
            account_id: Some(account_id.into()),
            fee: Money::zero_inr(),
            fee_breakdown: None,
            trace_context: None,
            product: Product::Delivery,
        }
    }

    /// Set the product the fill was booked under (default [`Product::Delivery`]; plan 0009).
    pub fn with_product(mut self, product: Product) -> Self {
        self.product = product;
        self
    }

    /// Returns correlation ID or falls back to client_order_id.
    pub fn correlation_id(&self) -> Uuid {
        self.correlation_id
            .unwrap_or(self.client_order_id.as_uuid())
    }

    /// Returns client ID or "default".
    pub fn client_id_str(&self) -> &str {
        self.client_id.as_deref().unwrap_or("default")
    }

    /// Returns account ID or "default".
    pub fn account_id_str(&self) -> &str {
        self.account_id.as_deref().unwrap_or("default")
    }

    /// Attaches a total fee with no itemized breakdown.
    pub fn with_fee(mut self, fee: Money) -> Self {
        self.fee = fee;
        self
    }

    /// Attaches an itemized fee breakdown, setting [`FillReport::fee`] to its total.
    ///
    /// # Errors
    /// Returns [`CoreError::CurrencyMismatch`] if the components are not all in one currency.
    pub fn with_fee_breakdown(mut self, breakdown: FeeBreakdown) -> Result<Self, CoreError> {
        self.fee = breakdown.total()?;
        self.fee_breakdown = Some(breakdown);
        Ok(self)
    }

    /// Attach an account ID for lot matching.
    pub fn with_account_id(mut self, account_id: impl Into<String>) -> Self {
        self.account_id = Some(account_id.into());
        self
    }

    /// Attach an explicit W3C trace context.
    pub fn with_trace_context(mut self, trace_context: TraceContext) -> Self {
        self.trace_context = Some(trace_context);
        self
    }
}

/// Itemized Indian equity/F&O transaction cost breakdown for a single fill.
///
/// Each component is computed by `tantra-market-compute::finance::india::costs`'s statutory
/// calculators; this type is just the shared wire shape they fill in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct FeeBreakdown {
    /// Broker commission.
    pub brokerage: Money,
    /// Securities Transaction Tax.
    pub stt: Money,
    /// Exchange transaction charges.
    pub exchange_charges: Money,
    /// Goods and Services Tax (on brokerage + exchange charges).
    pub gst: Money,
    /// Stamp duty.
    pub stamp_duty: Money,
    /// SEBI turnover fees.
    pub sebi_charges: Money,
    /// Depository participant charge incl. its GST (delivery sells; once per ISIN per day; gap 0023).
    #[serde(default = "zero_inr_money")]
    pub dp_charges: Money,
}

fn zero_inr_money() -> Money {
    Money::zero(crate::types::Currency::Inr)
}

impl FeeBreakdown {
    /// All-zero breakdown in `currency`.
    pub fn zero(currency: crate::types::Currency) -> Self {
        let z = Money::zero(currency);
        Self {
            brokerage: z,
            stt: z,
            exchange_charges: z,
            gst: z,
            stamp_duty: z,
            sebi_charges: z,
            dp_charges: z,
        }
    }

    /// Componentwise sum of two breakdowns.
    ///
    /// # Errors
    /// Propagates [`CoreError::CurrencyMismatch`] or overflow from
    /// [`Money::checked_add`].
    pub fn checked_add(&self, other: &FeeBreakdown) -> Result<FeeBreakdown, CoreError> {
        Ok(Self {
            brokerage: self.brokerage.checked_add(other.brokerage)?,
            stt: self.stt.checked_add(other.stt)?,
            exchange_charges: self.exchange_charges.checked_add(other.exchange_charges)?,
            gst: self.gst.checked_add(other.gst)?,
            stamp_duty: self.stamp_duty.checked_add(other.stamp_duty)?,
            sebi_charges: self.sebi_charges.checked_add(other.sebi_charges)?,
            dp_charges: self.dp_charges.checked_add(other.dp_charges)?,
        })
    }

    /// Sums every component into the total fee using exact `Decimal` arithmetic.
    ///
    /// # Errors
    /// Returns [`CoreError::CurrencyMismatch`] if any component is in a
    /// different currency than the brokerage component.
    pub fn total(&self) -> Result<Money, CoreError> {
        self.brokerage
            .checked_add(self.stt)?
            .checked_add(self.exchange_charges)?
            .checked_add(self.gst)?
            .checked_add(self.stamp_duty)?
            .checked_add(self.sebi_charges)?
            .checked_add(self.dp_charges)
    }
}

/// Reason an order or modification was refused after submission (by the
/// exchange/broker, or by expiring unfilled).
///
/// Distinct from a pre-trade risk-gate refusal, which never produces an
/// [`OrderEvent`] at all — see [`crate::events::ExecutionEvent::RiskRefused`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "reason", content = "detail", rename_all = "snake_case")]
pub enum RejectReason {
    /// Rejected by the exchange or broker, with their message.
    ExchangeRejected(String),
    /// Expired unfilled per its time-in-force.
    Expired,
    /// Refused for insufficient margin.
    InsufficientMargin,
}

/// Tag-only mirror of [`OrderEvent`]'s variants, for filtering/logging
/// without carrying the full payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderEventKind {
    /// See [`OrderEvent::Acked`].
    Acked,
    /// See [`OrderEvent::Filled`].
    Filled,
    /// See [`OrderEvent::Rejected`].
    Rejected,
    /// See [`OrderEvent::Cancelled`].
    Cancelled,
}

/// A single lifecycle event for an order, wrapping the existing
/// acknowledgement/fill/rejection/cancellation payloads into one stream type.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum OrderEvent {
    /// The order was acknowledged by the broker/exchange.
    Acked(OrderAck),
    /// The order (or part of it) was filled.
    Filled(Box<FillReport>),
    /// The order was rejected after submission.
    Rejected {
        /// This platform's order id.
        order_id: String,
        /// Why it was rejected.
        reason: RejectReason,
    },
    /// The order was cancelled.
    Cancelled {
        /// This platform's order id.
        order_id: String,
    },
}

impl OrderEvent {
    /// Returns this event's tag-only [`OrderEventKind`].
    pub fn kind(&self) -> OrderEventKind {
        match self {
            Self::Acked(_) => OrderEventKind::Acked,
            Self::Filled(_) => OrderEventKind::Filled,
            Self::Rejected { .. } => OrderEventKind::Rejected,
            Self::Cancelled { .. } => OrderEventKind::Cancelled,
        }
    }
}
