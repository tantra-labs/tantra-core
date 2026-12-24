//! Typed AI/LLM Decision Engine types and strict validation harness.
//!
//! Language models are untrusted for direct execution. All LLM decisions
//! must strictly deserialize into the closed [`Decision`] enum, and pass
//! validation before ever reaching the risk gate or execution service.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::ids::AlgoId;
use crate::order::OrderSide;
use crate::types::{InstrumentId, Price, Quantity};

/// Closed enum representing all permissible strategy decisions.
///
/// NOTE: Uses `deny_unknown_fields` to prevent LLMs from injecting hallucinations
/// or extra unauthorized parameters. This is the closed decision grammar
// that feeds into the risk gate and execution service.
///
/// Deserialisation goes through a private wire form ([`DecisionWire`]) so the
/// legacy `PlaceOrder.symbol` key, the `EXCHANGE:SYMBOL` string form of
/// `instrument` and the [`AlgoId::FORMAT`] check are handled at the boundary
/// (tantra-core plan 0008, schema v22).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "action",
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "DecisionWire"
)]
pub enum Decision {
    /// Place a new order (buy or sell).
    ///
    /// SEBI Retail Algo Circular mandates a non-empty `algo_id`.
    PlaceOrder {
        /// Instrument to trade. Accepts the object form, the qualified string
        /// `"NSE:RELIANCE"`, or the legacy `symbol` key (bare symbol means NSE).
        instrument: InstrumentId,
        /// Order side
        side: OrderSide,
        /// Desired quantity
        qty: Quantity,
        /// Limit price ceiling (optional; if None, market order requested)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        price_limit: Option<Price>,
        /// Mandatory algo ID for SEBI audit trail
        algo_id: AlgoId,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Modify an existing order's quantity or price.
    ModifyOrder {
        /// Instrument to modify
        instrument: InstrumentId,
        /// New desired quantity (None leaves quantity unchanged)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new_qty: Option<Quantity>,
        /// New limit price if applicable (None leaves price unchanged)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new_price: Option<Price>,
        /// Mandatory algo ID for SEBI audit trail
        algo_id: AlgoId,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Cancel an existing order.
    CancelOrder {
        /// Instrument to cancel
        instrument: InstrumentId,
        /// Algo ID to cancel (if None, cancel all algos for this instrument)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        algo_id: Option<AlgoId>,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Emergency cancel-all decision
    CancelAll {
        /// Algo ID to cancel (if None, cancel all algos)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        algo_id: Option<AlgoId>,
        /// Explanation
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
    /// Hold decision (no market action)
    Hold {
        /// Explanation for holding
        #[serde(default, skip_serializing_if = "Option::is_none")]
        reason: Option<String>,
    },
}

/// Wire form of [`Decision`] (deserialisation only).
#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
enum DecisionWire {
    PlaceOrder {
        #[serde(default)]
        instrument: Option<serde_json::Value>,
        #[serde(default)]
        symbol: Option<String>,
        side: OrderSide,
        qty: Quantity,
        #[serde(default)]
        price_limit: Option<Price>,
        algo_id: String,
        #[serde(default)]
        rationale: Option<String>,
    },
    ModifyOrder {
        instrument: InstrumentId,
        #[serde(default)]
        new_qty: Option<Quantity>,
        #[serde(default)]
        new_price: Option<Price>,
        algo_id: String,
        #[serde(default)]
        rationale: Option<String>,
    },
    CancelOrder {
        instrument: InstrumentId,
        #[serde(default)]
        algo_id: Option<String>,
        #[serde(default)]
        rationale: Option<String>,
    },
    CancelAll {
        #[serde(default)]
        algo_id: Option<String>,
        #[serde(default)]
        reason: Option<String>,
    },
    Hold {
        #[serde(default)]
        reason: Option<String>,
    },
}

fn wire_instrument(
    instrument: Option<serde_json::Value>,
    symbol: Option<String>,
) -> Result<InstrumentId, CoreError> {
    match (instrument, symbol) {
        (Some(_), Some(_)) => Err(CoreError::Validation(
            "PlaceOrder: give either `instrument` or legacy `symbol`, not both".into(),
        )),
        (None, None) => Err(CoreError::Validation(
            "PlaceOrder: missing `instrument` (object or \"EXCHANGE:SYMBOL\")".into(),
        )),
        (None, Some(sym)) => {
            if sym.contains(':') {
                InstrumentId::parse_qualified(&sym)
            } else {
                InstrumentId::try_new(crate::types::Exchange::Nse, &sym)
            }
        }
        (Some(serde_json::Value::String(raw)), None) => {
            if raw.contains(':') {
                InstrumentId::parse_qualified(&raw)
            } else {
                Err(CoreError::Validation(format!(
                    "PlaceOrder.instrument string must be EXCHANGE:SYMBOL, got '{raw}'"
                )))
            }
        }
        (Some(value), None) => serde_json::from_value::<InstrumentId>(value)
            .map_err(|e| CoreError::Validation(format!("PlaceOrder.instrument: {e}"))),
    }
}

impl TryFrom<DecisionWire> for Decision {
    type Error = CoreError;

    fn try_from(wire: DecisionWire) -> Result<Self, CoreError> {
        Ok(match wire {
            DecisionWire::PlaceOrder {
                instrument,
                symbol,
                side,
                qty,
                price_limit,
                algo_id,
                rationale,
            } => Decision::PlaceOrder {
                instrument: wire_instrument(instrument, symbol)?,
                side,
                qty,
                price_limit,
                algo_id: AlgoId::parse(algo_id)?,
                rationale,
            },
            DecisionWire::ModifyOrder {
                instrument,
                new_qty,
                new_price,
                algo_id,
                rationale,
            } => Decision::ModifyOrder {
                instrument,
                new_qty,
                new_price,
                algo_id: AlgoId::parse(algo_id)?,
                rationale,
            },
            DecisionWire::CancelOrder {
                instrument,
                algo_id,
                rationale,
            } => Decision::CancelOrder {
                instrument,
                algo_id: algo_id.map(AlgoId::parse).transpose()?,
                rationale,
            },
            DecisionWire::CancelAll { algo_id, reason } => Decision::CancelAll {
                algo_id: algo_id.map(AlgoId::parse).transpose()?,
                reason,
            },
            DecisionWire::Hold { reason } => Decision::Hold { reason },
        })
    }
}

impl Decision {
    /// The SEBI algo-id format this crate enforces (alias of [`AlgoId::FORMAT`]).
    pub const ALGO_ID_FORMAT: &'static str = AlgoId::FORMAT;

    /// The decision's algo id (already format-checked at deserialisation).
    ///
    /// `None` for decisions that carry none (`Hold`, or an unscoped
    /// `CancelOrder`/`CancelAll`).
    pub fn typed_algo_id(&self) -> Option<AlgoId> {
        match self {
            Self::PlaceOrder { algo_id, .. } | Self::ModifyOrder { algo_id, .. } => {
                Some(algo_id.clone())
            }
            Self::CancelOrder { algo_id, .. } | Self::CancelAll { algo_id, .. } => algo_id.clone(),
            Self::Hold { .. } => None,
        }
    }

    /// Validate structural sanity rules not already enforced by the types:
    /// - Quantities must be positive.
    /// - Price limits must be positive.
    /// - `CancelOrder` must name an algo id.
    ///
    /// Algo-id format is enforced at deserialisation ([`AlgoId::parse`]).
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::PlaceOrder {
                qty, price_limit, ..
            } => {
                if !qty.is_positive() {
                    return Err(CoreError::Validation(format!(
                        "Quantity must be strictly positive, got {}",
                        qty
                    )));
                }
                if let Some(price) = price_limit {
                    if !price.is_positive() {
                        return Err(CoreError::Validation(format!(
                            "Price limit must be positive, got {}",
                            price
                        )));
                    }
                }
                Ok(())
            }
            Self::CancelOrder { algo_id: None, .. } => {
                Err(CoreError::Validation("algo_id cannot be empty".to_string()))
            }
            Self::ModifyOrder { .. }
            | Self::CancelOrder { .. }
            | Self::CancelAll { .. }
            | Self::Hold { .. } => Ok(()),
        }
    }

    /// Parse a JSON string into a validated Decision.
    pub fn from_json_str(s: &str) -> Result<Self, CoreError> {
        let decision: Self = serde_json::from_str(s)
            .map_err(|e| CoreError::Validation(format!("Failed to parse LLM decision: {e}")))?;
        decision.validate()?;
        Ok(decision)
    }
}
