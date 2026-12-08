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
use crate::types::{Price, Quantity};

/// Closed enum representing all permissible strategy decisions.
///
/// NOTE: Uses `deny_unknown_fields` to prevent LLMs from injecting hallucinations
/// or extra unauthorized parameters. This is the closed decision grammar
// that feeds into the risk gate and execution service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Decision {
    /// Place a new order (buy or sell).
    ///
    /// SEBI Retail Algo Circular mandates a non-empty `algo_id`.
    PlaceOrder {
        /// Symbol to trade (e.g. "RELIANCE")
        symbol: String,
        /// Order side
        side: OrderSide,
        /// Desired quantity
        qty: Quantity,
        /// Limit price ceiling (optional; if None, market order requested)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        price_limit: Option<Price>,
        /// Mandatory algo ID for SEBI audit trail
        algo_id: String,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Modify an existing order's quantity or price.
    ModifyOrder {
        /// Instrument to modify
        instrument: crate::types::InstrumentId,
        /// New desired quantity (None leaves quantity unchanged)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new_qty: Option<Quantity>,
        /// New limit price if applicable (None leaves price unchanged)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        new_price: Option<Price>,
        /// Mandatory algo ID for SEBI audit trail
        algo_id: String,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Cancel an existing order.
    CancelOrder {
        /// Instrument to cancel
        instrument: crate::types::InstrumentId,
        /// Algo ID to cancel (if None, cancel all algos for this instrument)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        algo_id: Option<String>,
        /// Optional reasoning from the model
        #[serde(default, skip_serializing_if = "Option::is_none")]
        rationale: Option<String>,
    },
    /// Emergency cancel-all decision
    CancelAll {
        /// Algo ID to cancel (if None, cancel all algos)
        #[serde(default, skip_serializing_if = "Option::is_none")]
        algo_id: Option<String>,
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

impl Decision {
    /// The SEBI algo-id format this crate enforces (alias of [`AlgoId::FORMAT`]).
    pub const ALGO_ID_FORMAT: &'static str = AlgoId::FORMAT;

    /// Validates a SEBI algo id against [`AlgoId::FORMAT`].
    fn validate_algo_id(algo_id: &str) -> Result<(), CoreError> {
        AlgoId::parse(algo_id).map(|_| ())
    }

    /// The decision's algo id as a validated [`AlgoId`].
    ///
    /// `Ok(None)` for decisions that carry none (`Hold`, or an unscoped
    /// `CancelOrder`/`CancelAll`); `Err` when a present id violates
    /// [`AlgoId::FORMAT`].
    pub fn typed_algo_id(&self) -> Result<Option<AlgoId>, CoreError> {
        match self {
            Self::PlaceOrder { algo_id, .. } | Self::ModifyOrder { algo_id, .. } => {
                AlgoId::parse(algo_id).map(Some)
            }
            Self::CancelOrder { algo_id, .. } | Self::CancelAll { algo_id, .. } => {
                algo_id.as_deref().map(AlgoId::parse).transpose()
            }
            Self::Hold { .. } => Ok(None),
        }
    }

    /// Validate that the decision adheres to structural sanity rules:
    /// - Quantities must be positive.
    /// - Price limits must be positive.
    /// - Symbols must not be empty.
    /// - Algo IDs must not be empty and must match [`Decision::ALGO_ID_FORMAT`].
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::PlaceOrder {
                symbol,
                side: _,
                qty,
                price_limit,
                algo_id,
                ..
            } => {
                if symbol.trim().is_empty() {
                    return Err(CoreError::Validation("Symbol cannot be empty".to_string()));
                }
                if algo_id.trim().is_empty() {
                    return Err(CoreError::Validation("algo_id cannot be empty".to_string()));
                }
                Self::validate_algo_id(algo_id)?;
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
            Self::ModifyOrder {
                instrument: _,
                new_qty: _,
                new_price: _,
                algo_id,
                ..
            } => {
                if algo_id.trim().is_empty() {
                    return Err(CoreError::Validation("algo_id cannot be empty".to_string()));
                }
                Self::validate_algo_id(algo_id)?;
                Ok(())
            }
            Self::CancelOrder {
                instrument: _,
                algo_id,
                ..
            } => {
                if algo_id.as_ref().is_none_or(|a| a.trim().is_empty()) {
                    return Err(CoreError::Validation("algo_id cannot be empty".to_string()));
                }
                if let Some(id) = algo_id {
                    Self::validate_algo_id(id)?;
                }
                Ok(())
            }
            Self::CancelAll { algo_id, .. } => {
                if let Some(a) = algo_id {
                    if a.trim().is_empty() {
                        return Err(CoreError::Validation("algo_id cannot be empty".to_string()));
                    }
                    Self::validate_algo_id(a)?;
                }
                Ok(())
            }
            Self::Hold { .. } => Ok(()),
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
