//! Portfolio snapshot wire contracts.
//!
//! These cross the Heart engine (`tantra-ledger`) → House API (`tantra-runtime`) →
//! Face UI (`tantra-ui`) boundary, so they're Kernel wire types, not
//! ledger-internal engine state.

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ids::{AccountId, LotId};
use crate::instrument::PositionSide;
use crate::product::Product;
use crate::types::{InstrumentId, Money, Price, Quantity};

/// Where a portfolio's numbers come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PortfolioMode {
    /// Real money, real broker.
    Live,
    /// Simulated fills against a real broker account/paper account.
    Paper,
    /// Historical backtest run.
    Backtest,
}

/// Where a portfolio's positions were sourced from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PortfolioSource {
    /// Reconciled from the broker's own books.
    Broker,
    /// Tracked entirely in-process (paper/backtest).
    Simulated,
}

/// An open intraday or carried position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioPosition {
    /// The instrument held.
    pub instrument: InstrumentId,
    /// Net direction.
    pub side: PositionSide,
    /// Net quantity held.
    pub quantity: Quantity,
    /// Volume-weighted average entry price.
    pub avg_price: Price,
    /// Mark-to-market profit/loss, not yet realized.
    pub unrealized_pnl: Money,
    /// Profit/loss already realized on this instrument today.
    pub realized_pnl: Money,
}

/// A T+1 delivery holding (as opposed to an intraday position).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioHolding {
    /// The instrument held.
    pub instrument: InstrumentId,
    /// Quantity held.
    pub quantity: Quantity,
    /// Volume-weighted average acquisition price.
    pub avg_price: Price,
    /// Current mark-to-market value of the holding.
    pub current_value: Money,
}

/// Aggregate options Greeks for a portfolio (or a single position).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioGreeks {
    /// Price sensitivity.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub delta: Decimal,
    /// Delta's sensitivity to price.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub gamma: Decimal,
    /// Time decay.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub theta: Decimal,
    /// Sensitivity to implied volatility.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub vega: Decimal,
}

/// Account-level cash and margin totals.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioTotals {
    /// Free cash balance.
    pub cash: Money,
    /// Margin currently blocked by open positions/orders.
    pub margin_used: Money,
    /// Margin still available to deploy.
    pub margin_available: Money,
    /// Total profit/loss, realized plus unrealized.
    pub total_pnl: Money,
    /// Net worth: cash plus mark-to-market value of all holdings/positions.
    pub net_worth: Money,
}

/// Identifies the account a snapshot belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioAccount {
    /// Broker or internal account identifier.
    pub account_id: AccountId,
    /// Live, paper, or backtest.
    pub mode: PortfolioMode,
    /// Broker-reconciled or simulated.
    pub source: PortfolioSource,
}

/// A full point-in-time view of an account's positions, holdings, and
/// totals — the wire contract served by the portfolio API and consumed by
/// the dashboard.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PortfolioSnapshot {
    /// Which account this snapshot describes.
    pub account: PortfolioAccount,
    /// Open intraday/carried positions.
    pub positions: Vec<PortfolioPosition>,
    /// T+1 delivery holdings.
    pub holdings: Vec<PortfolioHolding>,
    /// Cash/margin/PnL totals.
    pub totals: PortfolioTotals,
    /// Aggregate options Greeks, if the account holds any options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub greeks: Option<PortfolioGreeks>,
    /// When this snapshot was taken.
    pub timestamp: DateTime<Utc>,
}

/// A FIFO tax lot: the canonical cost-basis record for strict FIFO settlement
/// accounting (root gap 0014; single owner, re-exported by `tantra-ledger`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TaxLot {
    pub lot_id: LotId,
    pub account_id: AccountId,
    pub instrument: InstrumentId,
    pub side: PositionSide,
    pub entry_price: Price,
    pub quantity: Quantity,
    pub remaining_quantity: Quantity,
    pub entry_date: NaiveDate,
    pub created_at: DateTime<Utc>,
}

impl TaxLot {
    /// True once the lot has been fully matched away.
    pub fn is_exhausted(&self) -> bool {
        self.remaining_quantity.value() <= Decimal::ZERO
    }
}

/// Default long-term holding threshold (days) for delivery equity lots.
pub const DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS: u32 = 365;

/// Product-aware classification of a tax lot (gap 0015; consumer: ledger gap 0020).
///
/// `holding_threshold_days: None` means the lot never qualifies as long-term
/// (intraday/speculative or slab-taxed classes); `Some(n)` means long-term when
/// the holding period exceeds `n` days.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LotClassification {
    pub lot_id: LotId,
    pub product: Product,
    pub holding_threshold_days: Option<u32>,
}

impl LotClassification {
    /// Delivery equity lot with the default 365-day threshold.
    pub fn delivery_equity(lot_id: LotId) -> Self {
        Self {
            lot_id,
            product: Product::Delivery,
            holding_threshold_days: Some(DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS),
        }
    }

    /// True when `holding_days` strictly exceeds the threshold; never for `None`
    /// thresholds or negative day counts.
    pub fn is_long_term(&self, holding_days: i64) -> bool {
        match self.holding_threshold_days {
            Some(n) => holding_days > i64::from(n),
            None => false,
        }
    }
}

/// Realized gain/loss details for a matched tax lot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct MatchedLot {
    pub lot_id: LotId,
    pub matched_quantity: Quantity,
    pub entry_price: Price,
    pub exit_price: Price,
    pub realized_pnl: Money,
    pub holding_period_days: i64,
    pub is_long_term: bool,
}

/// Aggregate position record: an account's net exposure in an instrument.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PositionRecord {
    pub account_id: AccountId,
    pub instrument: InstrumentId,
    pub side: PositionSide,
    pub quantity: Quantity,
    pub avg_price: Price,
    pub realized_pnl: Money,
    pub unrealized_pnl: Money,
    pub lots: Vec<TaxLot>,
    pub updated_at: DateTime<Utc>,
}
