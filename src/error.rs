//! Error types for tantra-core.

use crate::types::Currency;
use thiserror::Error;

/// Core domain errors.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum CoreError {
    /// Arithmetic attempted across two different currencies
    #[error("currency mismatch: {left} vs {right}")]
    CurrencyMismatch {
        /// Left-hand currency
        left: Currency,
        /// Right-hand currency
        right: Currency,
    },

    /// Client order id is not a UUID
    #[error("invalid client order id (expected a UUID): '{0}'")]
    InvalidClientOrderId(String),

    /// Order specification (modify/cancel/GTT/super/convert) failed validation
    #[error("invalid order spec: {0}")]
    InvalidOrderSpec(String),

    /// Broker symbol reference failed validation
    #[error("invalid broker symbol ref: {0}")]
    InvalidBrokerSymbolRef(String),

    /// Invalid exchange identifier
    #[error("unknown exchange: '{0}' (expected NSE, BSE, NFO, MCX, or CDS)")]
    InvalidExchange(String),

    /// Unknown country code
    #[error("unknown country: '{0}' (expected IN, US, UK, or JP)")]
    InvalidCountry(String),

    /// Invalid decimal string for price
    #[error("failed to parse decimal price: '{0}'")]
    InvalidPrice(String),

    /// Negative price
    #[error("price cannot be negative: '{0}'")]
    NegativePrice(String),

    /// Invalid decimal string for quantity
    #[error("failed to parse decimal quantity: '{0}'")]
    InvalidQuantity(String),

    /// Negative quantity
    #[error("quantity cannot be negative: '{0}'")]
    NegativeQuantity(String),

    /// Unknown currency code
    #[error("unknown currency: '{0}' (expected INR, USD, EUR, or GBP)")]
    InvalidCurrency(String),

    /// Validation error for decisions or requests
    #[error("validation failure: {0}")]
    Validation(String),

    /// OHLCV bar violates its price-ordering invariant
    #[error("invalid bar: {0}")]
    InvalidBar(BarViolation),

    /// Trading session window violates its time-ordering invariant
    #[error("invalid session window: {0}")]
    InvalidSession(SessionViolation),

    /// Wire payload stamped with a schema version outside the supported window
    #[error("unsupported wire schema version {found} (supported {min}..={max})")]
    UnsupportedSchemaVersion {
        /// Version found on the wire
        found: u32,
        /// Oldest supported version
        min: u32,
        /// Newest supported version
        max: u32,
    },
}

/// Typed reason a [`crate::Bar`] failed validation.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum BarViolation {
    /// `high` is below `open` or `close`
    #[error("high is below open or close")]
    HighBelowBody,
    /// `low` is above `open` or `close`
    #[error("low is above open or close")]
    LowAboveBody,
    /// `high` is below `low`
    #[error("high is below low")]
    HighBelowLow,
}

/// Typed reason a [`crate::SessionWindow`] failed validation.
#[derive(Debug, Clone, Copy, Error, PartialEq, Eq)]
pub enum SessionViolation {
    /// Non-overnight window requires `open < close`
    #[error("close must be after open for a non-overnight session")]
    CloseNotAfterOpen,
    /// Overnight window requires `close < open`
    #[error("close must be before open for an overnight session")]
    OvernightNotWrapping,
}
