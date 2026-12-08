//! Pure performance summary wire DTO (plan 0026 Phase 0.2).
//!
//! Money fields are [`Decimal`] (canonical string on the wire). `f64` is used
//! only for dimensionless statistics (ratios, rates, annualised figures) that
//! are never summed into balances.

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Closed-trade statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TradeSummary {
    /// Number of closed trades.
    pub n_trades: u64,
    /// Trades with positive PnL.
    pub n_wins: u64,
    /// Trades with negative PnL.
    pub n_losses: u64,
    /// Trades with zero PnL.
    pub n_flat: u64,
    /// Fraction of winning trades (dimensionless).
    pub win_rate: f64,
    /// Sum of winning PnL.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub gross_profit: Decimal,
    /// Sum of losing PnL (absolute value).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub gross_loss: Decimal,
    /// Gross profit over gross loss (dimensionless); `None` when undefined.
    pub profit_factor: Option<f64>,
    /// Mean winning PnL; `None` when no wins.
    #[serde(default, with = "crate::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    pub avg_win: Option<Decimal>,
    /// Mean losing PnL; `None` when no losses.
    #[serde(default, with = "crate::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    pub avg_loss: Option<Decimal>,
    /// Net PnL over all trades.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub total_pnl: Decimal,
    /// Mean PnL per trade.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub expectancy: Decimal,
    /// Total fees paid.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub total_fees: Decimal,
}

/// Equity-curve statistics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct EquitySummary {
    /// Number of return periods observed.
    pub n_periods: u64,
    /// Total return over the window (dimensionless).
    pub total_return: f64,
    /// Annualised return (dimensionless).
    pub annualized_return: f64,
    /// Annualised volatility (dimensionless).
    pub annualized_volatility: f64,
    /// Sharpe ratio; `None` when undefined.
    pub sharpe: Option<f64>,
    /// Sortino ratio; `None` when undefined.
    pub sortino: Option<f64>,
    /// Maximum drawdown in currency units.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub max_drawdown: Decimal,
    /// Maximum drawdown as a fraction of peak equity (dimensionless).
    pub max_drawdown_pct: f64,
    /// Calmar ratio; `None` when undefined.
    pub calmar: Option<f64>,
}

/// Trade plus equity performance summary.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PerformanceSummary {
    /// Closed-trade statistics.
    pub trades: TradeSummary,
    /// Equity-curve statistics.
    pub equity: EquitySummary,
}
