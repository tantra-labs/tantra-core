//! Conditional-order, margin and position-conversion DTOs (core gap 0024).

use crate::error::CoreError;
use crate::ids::{AlgoId, ClientOrderId};
use crate::instrument::VenueOrderId;
use crate::order::{OrderRequest, OrderSide, OrderType, TimeInForce};
use crate::product::Product;
use crate::types::{InstrumentId, Money, Price, Quantity};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

fn bad<T>(m: impl Into<String>) -> Result<T, CoreError> {
    Err(CoreError::InvalidOrderSpec(m.into()))
}

/// GTT trigger kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GttTriggerKind {
    /// One trigger, one leg.
    Single,
    /// One-cancels-other: two legs.
    Oco,
}

/// One GTT leg: when `trigger_price` is hit, place the order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GttLeg {
    /// Trigger price.
    pub trigger_price: Price,
    /// Order side placed on trigger.
    pub side: OrderSide,
    /// Order type placed on trigger.
    pub order_type: OrderType,
    /// Quantity placed on trigger.
    pub quantity: Quantity,
}

/// Good-till-triggered order specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GttOrderSpec {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Trigger kind.
    pub kind: GttTriggerKind,
    /// Legs (1 for Single, 2 for Oco).
    pub legs: Vec<GttLeg>,
    /// Product.
    pub product: Product,
    /// SEBI algo id.
    pub algo_id: AlgoId,
    /// Optional client id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

impl GttOrderSpec {
    /// Validate leg count, quantities, and OCO shape.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] describing the first violation.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.algo_id.is_empty() {
            return bad("gtt requires a non-empty algo_id");
        }
        let want = match self.kind {
            GttTriggerKind::Single => 1,
            GttTriggerKind::Oco => 2,
        };
        if self.legs.len() != want {
            return bad(format!("{:?} gtt needs exactly {want} leg(s)", self.kind));
        }
        if self.legs.iter().any(|l| !l.quantity.is_positive()) {
            return bad("gtt leg quantity must be > 0");
        }
        if self.legs.iter().any(|l| !l.trigger_price.is_positive()) {
            return bad("gtt trigger price must be > 0");
        }
        if self.kind == GttTriggerKind::Oco {
            if self.legs[0].side != self.legs[1].side {
                return bad("oco legs must share the same side");
            }
            if self.legs[0].trigger_price == self.legs[1].trigger_price {
                return bad("oco legs must have distinct trigger prices");
            }
        }
        Ok(())
    }

    /// Validating constructor.
    ///
    /// # Errors
    /// See [`Self::validate`].
    pub fn try_new(
        instrument: InstrumentId,
        kind: GttTriggerKind,
        legs: Vec<GttLeg>,
        product: Product,
        algo_id: AlgoId,
        client_id: Option<String>,
    ) -> Result<Self, CoreError> {
        let s = Self {
            instrument,
            kind,
            legs,
            product,
            algo_id,
            client_id,
        };
        s.validate()?;
        Ok(s)
    }
}

/// GTT lifecycle status.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GttStatus {
    /// Waiting for trigger.
    Active,
    /// Triggered and order placed.
    Triggered,
    /// Cancelled.
    Cancelled,
    /// Expired.
    Expired,
    /// Rejected by the venue.
    Rejected,
}

/// A GTT as listed by the venue.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct GttOrder {
    /// Venue GTT id.
    pub id: VenueOrderId,
    /// Specification.
    pub spec: GttOrderSpec,
    /// Status.
    pub status: GttStatus,
}

/// Super (bracket) order: entry plus target and stop-loss.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SuperOrderSpec {
    /// Entry order.
    pub entry: OrderRequest,
    /// Target price.
    pub target_price: Price,
    /// Stop-loss price.
    pub stop_loss_price: Price,
    /// Optional trailing stop jump.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trailing_jump: Option<Price>,
}

impl SuperOrderSpec {
    /// Validate target/stop ordering for the entry side and trailing jump.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] describing the first violation.
    pub fn validate(&self) -> Result<(), CoreError> {
        let ok = match self.entry.side {
            OrderSide::Buy => self.target_price > self.stop_loss_price,
            OrderSide::Sell => self.target_price < self.stop_loss_price,
        };
        if !ok {
            return bad("target/stop ordering invalid for entry side");
        }
        if self.trailing_jump.is_some_and(|j| !j.is_positive()) {
            return bad("trailing_jump must be > 0");
        }
        Ok(())
    }

    /// Validating constructor.
    ///
    /// # Errors
    /// See [`Self::validate`].
    pub fn try_new(
        entry: OrderRequest,
        target_price: Price,
        stop_loss_price: Price,
        trailing_jump: Option<Price>,
    ) -> Result<Self, CoreError> {
        let s = Self {
            entry,
            target_price,
            stop_loss_price,
            trailing_jump,
        };
        s.validate()?;
        Ok(s)
    }
}

/// Smart order: drive the net position to `position_size`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SmartOrderSpec {
    /// Client order id.
    pub client_order_id: ClientOrderId,
    /// Instrument.
    pub instrument: InstrumentId,
    /// Product.
    pub product: Product,
    /// Signed target net position.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub position_size: Decimal,
    /// Order type used to reach the target.
    pub order_type: OrderType,
    /// Time in force.
    pub tif: TimeInForce,
    /// SEBI algo id.
    pub algo_id: AlgoId,
    /// Optional client id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

/// Request to convert a position between products.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PositionConvertRequest {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Position side.
    pub side: OrderSide,
    /// Quantity to convert.
    pub quantity: Quantity,
    /// Source product.
    pub from: Product,
    /// Target product.
    pub to: Product,
    /// Optional client id.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub client_id: Option<String>,
}

impl PositionConvertRequest {
    /// Validate `from != to` and `quantity > 0`.
    ///
    /// # Errors
    /// [`CoreError::InvalidOrderSpec`] describing the first violation.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.from == self.to {
            return bad("convert requires from != to");
        }
        if !self.quantity.is_positive() {
            return bad("convert quantity must be > 0");
        }
        Ok(())
    }

    /// Validating constructor.
    ///
    /// # Errors
    /// See [`Self::validate`].
    pub fn try_new(
        instrument: InstrumentId,
        side: OrderSide,
        quantity: Quantity,
        from: Product,
        to: Product,
        client_id: Option<String>,
    ) -> Result<Self, CoreError> {
        let r = Self {
            instrument,
            side,
            quantity,
            from,
            to,
            client_id,
        };
        r.validate()?;
        Ok(r)
    }
}

/// Margin requirement breakdown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MarginBreakdown {
    /// Initial margin.
    pub initial: Money,
    /// SPAN margin.
    pub span: Money,
    /// Exposure margin.
    pub exposure: Money,
    /// Option premium component.
    pub option_premium: Money,
    /// Hedge benefit (reduction).
    pub hedge_benefit: Money,
    /// Final required margin.
    pub final_required: Money,
}
