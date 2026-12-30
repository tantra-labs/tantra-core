//! Canonical product taxonomy shared by ledger, exec, runtime and FFI.
//!
//! Broker wire tokens (CNC/MIS/NRML/MTF, `D`/`I`/`M`, ...) are an
//! anti-corruption-layer concern and live in `tantra-exec-*`; this enum is the
//! lossless superset they map onto (workspace gap 0014).

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// How a position is held, which drives margin, settlement and tax treatment.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Product {
    /// Cash and carry: Demat credit/debit on T+1 (Zerodha CNC).
    #[serde(alias = "cnc_delivery", alias = "Delivery")]
    Delivery,
    /// Margin intraday square-off, no Demat delivery (Zerodha MIS).
    #[serde(alias = "mis_intraday", alias = "Intraday")]
    Intraday,
    /// Normal F&O overnight margin / carry-forward (Zerodha NRML).
    #[serde(alias = "nrml_derivative")]
    Normal,
    /// Margin Trading Facility: funded delivery (Zerodha MTF).
    #[serde(alias = "mtf_margin")]
    Mtf,
    /// Cover order (market + stop-loss), intraday.
    ///
    /// Order *structure* belongs to `OrderVariety::Cover`; this variant is
    /// removed once tantra-exec plan 0006 migrates callers (core gap 0024).
    #[serde(alias = "CoverOrder")]
    CoverOrder,
    /// Bracket order (target + stop-loss), intraday.
    ///
    /// Order *structure* belongs to `OrderVariety::SuperBracket`; this variant
    /// is removed once tantra-exec plan 0006 migrates callers (core gap 0024).
    #[serde(alias = "BracketOrder")]
    BracketOrder,
}

impl Product {
    /// Serde default for payloads that carry no product: v22 and older wire
    /// data had no product field and everything was booked as delivery.
    pub const fn legacy_default() -> Self {
        Product::Delivery
    }

    /// Whether the product results in Demat settlement (T+1).
    pub fn requires_settlement(self) -> bool {
        matches!(self, Self::Delivery | Self::Mtf)
    }

    /// Whether the product must be squared off the same day.
    pub fn is_intraday(self) -> bool {
        matches!(self, Self::Intraday | Self::CoverOrder | Self::BracketOrder)
    }
}
