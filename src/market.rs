//! Canonical market data models and feeds normalization.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{BarViolation, CoreError};
use crate::signal::Timeframe;
use crate::types::{InstrumentId, Price, PriceBand, Quantity};

/// Level 2 market depth entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DepthLevel {
    /// Depth price level
    pub price: Price,
    /// Total quantity at this price
    pub quantity: Quantity,
    /// Number of open orders at this price (if provided by broker)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orders_count: Option<u32>,
}

/// Session statistics carried by broker quote / full / OI / prev-close packets.
///
/// Every field is optional: a packet fills only what the broker sent and
/// consumers merge successive packets.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionStats {
    /// Session open price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<Price>,
    /// Session high price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high: Option<Price>,
    /// Session low price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<Price>,
    /// Session close price (as reported by the feed)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub close: Option<Price>,
    /// Previous session close price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_close: Option<Price>,
    /// Average traded price
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atp: Option<Price>,
    /// Cumulative traded volume
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<Quantity>,
    /// Last traded quantity
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_qty: Option<Quantity>,
    /// Total buy quantity pending in the book
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_buy_qty: Option<Quantity>,
    /// Total sell quantity pending in the book
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_sell_qty: Option<Quantity>,
    /// Open interest
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oi: Option<Quantity>,
    /// Previous session open interest
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prev_oi: Option<Quantity>,
}

/// Canonical typed Tick enum for broker feeds.
///
/// Indian broker feeds (Zerodha, Upstox, Fyers) deliver ticks in different shapes:
/// - LTP only (lightweight mode)
/// - Best Bid/Ask quote (with optional price band)
/// - Full 5-level market depth
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "type", content = "data", rename_all = "snake_case")]
pub enum Tick {
    /// Last Traded Price tick.
    Ltp {
        /// Canonical instrument ID
        instrument: InstrumentId,
        /// Last traded price
        price: Price,
        /// Cumulative volume or last traded quantity
        volume: Quantity,
        /// Exchange timestamp
        exchange_ts: DateTime<Utc>,
        /// Local ingestion receive timestamp
        receive_ts: DateTime<Utc>,
    },
    /// Best Bid/Ask top-of-book quote tick.
    Quote {
        /// Canonical instrument ID
        instrument: InstrumentId,
        /// Best bid price
        bid: Price,
        /// Best ask price
        ask: Price,
        /// Best bid quantity
        bid_qty: Quantity,
        /// Best ask quantity
        ask_qty: Quantity,
        /// Last traded price (if available)
        last_price: Option<Price>,
        /// Exchange timestamp
        exchange_ts: DateTime<Utc>,
        /// Local ingestion receive timestamp
        receive_ts: DateTime<Utc>,
        /// Scrip price band enriched by market data feed
        #[serde(default, skip_serializing_if = "Option::is_none")]
        band: Option<PriceBand>,
    },
    /// Full market depth tick (L2).
    Depth {
        /// Canonical instrument ID
        instrument: InstrumentId,
        /// Bid depth levels (typically top 5 in Indian markets)
        bids: Vec<DepthLevel>,
        /// Ask depth levels (typically top 5 in Indian markets)
        asks: Vec<DepthLevel>,
        /// Last traded price
        last_price: Option<Price>,
        /// Exchange timestamp
        exchange_ts: DateTime<Utc>,
        /// Local ingestion receive timestamp
        receive_ts: DateTime<Utc>,
        /// Session statistics / open interest carried by full packets
        #[serde(default, skip_serializing_if = "Option::is_none")]
        stats: Option<SessionStats>,
    },
    /// Session statistics / OI / prev-close packet; any field may be absent
    /// and consumers merge successive packets.
    Stats {
        /// Canonical instrument ID
        instrument: InstrumentId,
        /// Last traded price (if the packet carried one)
        last_price: Option<Price>,
        /// Session statistics
        stats: SessionStats,
        /// Exchange timestamp
        exchange_ts: DateTime<Utc>,
        /// Local ingestion receive timestamp
        receive_ts: DateTime<Utc>,
    },
}

impl Tick {
    /// Get the instrument ID for this tick.
    pub fn instrument(&self) -> &InstrumentId {
        match self {
            Self::Ltp { instrument, .. } => instrument,
            Self::Quote { instrument, .. } => instrument,
            Self::Depth { instrument, .. } => instrument,
            Self::Stats { instrument, .. } => instrument,
        }
    }

    /// Get the receive timestamp for this tick.
    pub fn receive_ts(&self) -> DateTime<Utc> {
        match self {
            Self::Ltp { receive_ts, .. } => *receive_ts,
            Self::Quote { receive_ts, .. } => *receive_ts,
            Self::Depth { receive_ts, .. } => *receive_ts,
            Self::Stats { receive_ts, .. } => *receive_ts,
        }
    }

    /// Extract the most recent price from this tick if present.
    pub fn last_price(&self) -> Option<Price> {
        match self {
            Self::Ltp { price, .. } => Some(*price),
            Self::Quote {
                last_price, bid, ..
            } => last_price.or(Some(*bid)),
            Self::Depth {
                last_price, bids, ..
            } => last_price.or_else(|| bids.first().map(|b| b.price)),
            Self::Stats { last_price, .. } => *last_price,
        }
    }
}

/// Standard OHLCV bar / candle.
///
/// Invariants (enforced by [`Bar::try_new`] and on deserialization):
/// `high >= max(open, close)`, `low <= min(open, close)`, `high >= low`;
/// `volume` is non-negative by construction of [`Quantity`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "BarWire")]
pub struct Bar {
    /// Canonical instrument ID
    pub instrument: InstrumentId,
    /// Bar interval (width of the half-open window starting at `timestamp`)
    pub interval: Timeframe,
    /// Bar opening price
    pub open: Price,
    /// Bar high price
    pub high: Price,
    /// Bar low price
    pub low: Price,
    /// Bar closing price
    pub close: Price,
    /// Total volume during bar interval
    pub volume: Quantity,
    /// Bar OPEN time, UTC; the bar covers the half-open interval
    /// `[timestamp, timestamp + interval)`.
    pub timestamp: DateTime<Utc>,
}

/// Unvalidated wire shape of [`Bar`]; validated via `TryFrom`.
#[derive(Deserialize, JsonSchema)]
struct BarWire {
    instrument: InstrumentId,
    interval: Timeframe,
    open: Price,
    high: Price,
    low: Price,
    close: Price,
    volume: Quantity,
    timestamp: DateTime<Utc>,
}

impl TryFrom<BarWire> for Bar {
    type Error = CoreError;

    fn try_from(w: BarWire) -> Result<Self, Self::Error> {
        Bar::try_new(
            w.instrument,
            w.interval,
            w.open,
            w.high,
            w.low,
            w.close,
            w.volume,
            w.timestamp,
        )
    }
}

impl Bar {
    /// Validated constructor. `timestamp` is the bar OPEN time (UTC).
    ///
    /// # Errors
    /// [`CoreError::InvalidBar`] when the OHLC ordering is violated. Volume
    /// non-negativity is guaranteed by [`Quantity`] itself.
    #[allow(clippy::too_many_arguments)]
    pub fn try_new(
        instrument: InstrumentId,
        interval: Timeframe,
        open: Price,
        high: Price,
        low: Price,
        close: Price,
        volume: Quantity,
        timestamp: DateTime<Utc>,
    ) -> Result<Self, CoreError> {
        if high < open || high < close {
            return Err(CoreError::InvalidBar(BarViolation::HighBelowBody));
        }
        if low > open || low > close {
            return Err(CoreError::InvalidBar(BarViolation::LowAboveBody));
        }
        if high < low {
            return Err(CoreError::InvalidBar(BarViolation::HighBelowLow));
        }
        Ok(Self {
            instrument,
            interval,
            open,
            high,
            low,
            close,
            volume,
            timestamp,
        })
    }
}
