//! Order variety and leg selectors for modify/cancel routing (core gap 0024).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Structural variety of an order (selects the venue route).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum OrderVariety {
    /// Plain order.
    #[default]
    Regular,
    /// After-market order.
    Amo,
    /// Cover order (entry + mandatory stop-loss).
    Cover,
    /// Super / bracket order (entry + target + stop-loss).
    SuperBracket,
    /// Forever / good-till-triggered order.
    ForeverGtt,
    /// Iceberg order.
    Iceberg,
    /// Auction order.
    Auction,
}

/// Leg of a multi-leg order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OrderLeg {
    /// Entry leg.
    Entry,
    /// Target (profit) leg.
    Target,
    /// Stop-loss leg.
    StopLoss,
}
