//! Strategy/indicator signal wire contracts.

use std::fmt;
use std::str::FromStr;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::levels::LevelId;
use crate::order::OrderSide;
use crate::types::{InstrumentId, Money, Price, Quantity};

/// Standard bar/candle interval shared across signals, bars, and screener predicates.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Timeframe {
    /// 1 minute.
    #[serde(alias = "1", alias = "1m", alias = "M1")]
    M1,
    /// 5 minutes.
    #[serde(alias = "5", alias = "5m", alias = "M5")]
    M5,
    /// 15 minutes.
    #[serde(alias = "15", alias = "15m", alias = "M15")]
    M15,
    /// 30 minutes.
    #[serde(alias = "30", alias = "30m", alias = "M30")]
    M30,
    /// 1 hour.
    #[serde(alias = "60", alias = "1h", alias = "H1")]
    H1,
    /// 2 hours.
    #[serde(alias = "120", alias = "2h", alias = "H2")]
    H2,
    /// 4 hours.
    #[serde(alias = "240", alias = "4h", alias = "H4")]
    H4,
    /// 1 day.
    #[serde(alias = "1D", alias = "1d", alias = "D1")]
    D1,
    /// 1 week.
    #[serde(alias = "1W", alias = "1w", alias = "W1")]
    W1,
    /// 1 calendar month.
    #[serde(alias = "1M", alias = "1mo", alias = "Month1", alias = "MONTH1")]
    Month1,
}

impl Timeframe {
    /// Parses canonical (`m1`, `d1`, ...) or screener-wire (`1m`, `60`, `1h`, `1D`, `1W`, `1M`)
    /// timeframe strings.
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] if `text` is not a supported timeframe.
    pub fn parse_wire(text: &str) -> Result<Self, CoreError> {
        match text.trim() {
            "m1" | "M1" | "1" | "1m" => Ok(Self::M1),
            "m5" | "M5" | "5" | "5m" => Ok(Self::M5),
            "m15" | "M15" | "15" | "15m" => Ok(Self::M15),
            "m30" | "M30" | "30" | "30m" => Ok(Self::M30),
            "h1" | "H1" | "60" | "1h" => Ok(Self::H1),
            "h2" | "H2" | "120" | "2h" => Ok(Self::H2),
            "h4" | "H4" | "240" | "4h" => Ok(Self::H4),
            "d1" | "D1" | "1D" | "1d" => Ok(Self::D1),
            "w1" | "W1" | "1W" | "1w" => Ok(Self::W1),
            "month1" | "Month1" | "MONTH1" | "1M" | "1mo" => Ok(Self::Month1),
            other => Err(CoreError::Validation(format!(
                "unsupported timeframe: '{other}'"
            ))),
        }
    }

    /// Canonical snake-case label (`"m1"`, `"d1"`, `"month1"`, ...).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::M1 => "m1",
            Self::M5 => "m5",
            Self::M15 => "m15",
            Self::M30 => "m30",
            Self::H1 => "h1",
            Self::H2 => "h2",
            Self::H4 => "h4",
            Self::D1 => "d1",
            Self::W1 => "w1",
            Self::Month1 => "month1",
        }
    }

    /// Compact screener wire label (`"1m"`, `"1h"`, `"1D"`, `"1W"`, `"1M"`, ...).
    #[must_use]
    pub const fn as_wire_str(self) -> &'static str {
        match self {
            Self::M1 => "1m",
            Self::M5 => "5m",
            Self::M15 => "15m",
            Self::M30 => "30m",
            Self::H1 => "1h",
            Self::H2 => "2h",
            Self::H4 => "4h",
            Self::D1 => "1D",
            Self::W1 => "1W",
            Self::Month1 => "1M",
        }
    }
}

impl fmt::Display for Timeframe {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_wire_str())
    }
}

impl FromStr for Timeframe {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse_wire(s)
    }
}

/// The directional bias a signal expresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignalDirection {
    /// Expects price to rise.
    Bullish,
    /// Expects price to fall.
    Bearish,
    /// No directional edge.
    Neutral,
}

/// The holding horizon a signal is meant for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignalHorizon {
    /// Closed out same day.
    Intraday,
    /// Held days to a few weeks.
    Swing,
    /// Held weeks to months.
    Positional,
}

/// A single strategy/indicator signal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Signal {
    /// The instrument this signal is about.
    pub instrument: InstrumentId,
    /// Directional bias.
    pub direction: SignalDirection,
    /// Intended holding horizon.
    pub horizon: SignalHorizon,
    /// Bar interval the signal was computed on.
    pub timeframe: Timeframe,
    /// Confidence, in `[0, 1]`.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub strength: Decimal,
    /// Strategy/algo id that generated this signal.
    pub generated_by: String,
    /// When the signal was generated.
    pub timestamp: DateTime<Utc>,
    /// Target entry price for trade execution, if recommended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_price: Option<Price>,
    /// Recommended stop loss price level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<Price>,
    /// Recommended take profit price level.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub take_profit: Option<Price>,
    /// Current or computed volatility (e.g. ATR).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "crate::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    pub volatility_atr: Option<Decimal>,
}

impl Signal {
    /// Creates a new signal with core attributes and execution levels unset.
    pub fn new(
        instrument: InstrumentId,
        direction: SignalDirection,
        horizon: SignalHorizon,
        timeframe: Timeframe,
        strength: Decimal,
        generated_by: impl Into<String>,
        timestamp: DateTime<Utc>,
    ) -> Self {
        Self {
            instrument,
            direction,
            horizon,
            timeframe,
            strength,
            generated_by: generated_by.into(),
            timestamp,
            entry_price: None,
            stop_loss: None,
            take_profit: None,
            volatility_atr: None,
        }
    }

    /// Validated constructor for a canonical [`Signal`].
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `strength` is outside `0..=1`
    /// or `generated_by` is empty/whitespace.
    pub fn try_new(
        instrument: InstrumentId,
        direction: SignalDirection,
        horizon: SignalHorizon,
        timeframe: Timeframe,
        strength: Decimal,
        generated_by: impl Into<String>,
        timestamp: DateTime<Utc>,
    ) -> Result<Self, CoreError> {
        if !(Decimal::ZERO..=Decimal::ONE).contains(&strength) {
            return Err(CoreError::Validation(format!(
                "signal strength must be in 0..=1: {strength}"
            )));
        }
        let generated_by = generated_by.into();
        let trimmed = generated_by.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation(
                "signal generated_by must be non-empty".to_string(),
            ));
        }
        Ok(Self::new(
            instrument,
            direction,
            horizon,
            timeframe,
            strength,
            trimmed.to_string(),
            timestamp,
        ))
    }

    /// Attach a recommended entry price.
    pub fn with_entry_price(mut self, price: Price) -> Self {
        self.entry_price = Some(price);
        self
    }

    /// Attach a recommended stop loss level.
    pub fn with_stop_loss(mut self, stop_loss: Price) -> Self {
        self.stop_loss = Some(stop_loss);
        self
    }

    /// Attach a recommended take profit level.
    pub fn with_take_profit(mut self, take_profit: Price) -> Self {
        self.take_profit = Some(take_profit);
        self
    }

    /// Attach a volatility estimate (e.g. ATR).
    pub fn with_volatility_atr(mut self, volatility_atr: Decimal) -> Self {
        self.volatility_atr = Some(volatility_atr);
        self
    }
}

/// Request to scan for signals matching the given criteria.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SignalScanRequest {
    /// Instruments to scan. Empty means the full universe.
    pub universe: Vec<InstrumentId>,
    /// Restrict to this horizon, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub horizon: Option<SignalHorizon>,
    /// Restrict to this direction, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<SignalDirection>,
    /// Restrict to this timeframe, if set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeframe: Option<Timeframe>,
}

/// The matching signals for a [`SignalScanRequest`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SignalScanResponse {
    /// Matching signals.
    pub signals: Vec<Signal>,
}

/// Kind of strategy signal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SignalKind {
    /// Price breaking out of a level band.
    Breakout,
    /// Price reversing at a level.
    Reversal,
    /// Price retesting a broken level.
    Retest,
}

/// A strategy signal anchored to one or more levels on the level map.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StrategySignal {
    /// Intended trade side.
    pub side: OrderSide,
    /// Signal kind.
    pub kind: SignalKind,
    /// Levels this signal is anchored to (non-empty).
    pub ref_levels: Vec<LevelId>,
    /// Confidence in `0..=100`.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub confidence: Decimal,
    /// The instrument the signal is about.
    pub instrument: InstrumentId,
    /// When the signal was generated (injected — zero wall clock).
    pub timestamp: DateTime<Utc>,
    /// Optional strategy/generator identifier (e.g. `"elephant_edge"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generated_by: Option<String>,
}

impl StrategySignal {
    /// Validated constructor (delegates to [`Self::try_new`]).
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `ref_levels` is empty or
    /// `confidence` is outside `0..=100`.
    pub fn new(
        side: OrderSide,
        kind: SignalKind,
        ref_levels: Vec<LevelId>,
        confidence: Decimal,
        instrument: InstrumentId,
        timestamp: DateTime<Utc>,
    ) -> Result<Self, CoreError> {
        Self::try_new(side, kind, ref_levels, confidence, instrument, timestamp)
    }

    /// Validated constructor.
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `ref_levels` is empty or
    /// `confidence` is outside `0..=100`.
    pub fn try_new(
        side: OrderSide,
        kind: SignalKind,
        ref_levels: Vec<LevelId>,
        confidence: Decimal,
        instrument: InstrumentId,
        timestamp: DateTime<Utc>,
    ) -> Result<Self, CoreError> {
        if ref_levels.is_empty() {
            return Err(CoreError::Validation(
                "strategy signal must reference at least one level".to_string(),
            ));
        }
        if !(Decimal::ZERO..=Decimal::from(100)).contains(&confidence) {
            return Err(CoreError::Validation(format!(
                "signal confidence must be in 0..=100: {confidence}"
            )));
        }
        Ok(Self {
            side,
            kind,
            ref_levels,
            confidence,
            instrument,
            timestamp,
            generated_by: None,
        })
    }

    /// Attach a strategy/generator identifier.
    #[must_use]
    pub fn with_generated_by(mut self, generated_by: impl Into<String>) -> Self {
        self.generated_by = Some(generated_by.into());
        self
    }
}

/// Convert a [`StrategySignal`] into the canonical kernel [`Signal`].
///
/// Maps `Buy` -> [`SignalDirection::Bullish`], `Sell` ->
/// [`SignalDirection::Bearish`], strength = `confidence / 100`, horizon
/// [`SignalHorizon::Intraday`], timeframe [`Timeframe::M1`], generated by
/// `signal.generated_by` (defaulting to `"strategy_signal"`), with
/// entry/stop/take-profit levels unset.
impl From<StrategySignal> for Signal {
    fn from(signal: StrategySignal) -> Self {
        let direction = match signal.side {
            OrderSide::Buy => SignalDirection::Bullish,
            OrderSide::Sell => SignalDirection::Bearish,
        };
        let generated_by = signal
            .generated_by
            .as_deref()
            .unwrap_or("strategy_signal")
            .to_string();
        Signal::new(
            signal.instrument,
            direction,
            SignalHorizon::Intraday,
            Timeframe::M1,
            signal.confidence / Decimal::from(100),
            generated_by,
            signal.timestamp,
        )
    }
}

/// How a stop-loss level is evaluated for invalidation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum StopInvalidationMode {
    /// Stop triggers immediately when price touches the stop level.
    #[default]
    Touch,
    /// Stop triggers only on bar close beyond the stop level.
    Close,
    /// Stop is shielded against intrabar sweeps for `probation_bars` bars.
    SweepShield {
        /// Number of probation bars (must be >= 1).
        probation_bars: u8,
    },
}

impl StopInvalidationMode {
    /// Validated constructor for [`Self::SweepShield`].
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `probation_bars == 0`.
    pub fn sweep_shield(probation_bars: u8) -> Result<Self, CoreError> {
        if probation_bars == 0 {
            return Err(CoreError::Validation(
                "sweep_shield probation_bars must be at least 1".to_string(),
            ));
        }
        Ok(Self::SweepShield { probation_bars })
    }
}

/// Semantic anchor for where a stop-loss price is placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum StopEdgeKind {
    /// Opposite edge of the triggering zone.
    ZoneOppositeEdge,
    /// Back edge of the whole zone.
    WholeZoneBackEdge,
    /// Explicit user/strategy-supplied price.
    ExplicitPrice,
}

/// A single entry or exit tranche in a partial execution ladder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartialTranche {
    /// Human-readable tranche label (e.g. `"E1"`, `"T1"`).
    pub label: String,
    /// Fraction of total position allocated to this tranche, in `(0, 1]`.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub allocation_fraction: Decimal,
    /// Optional target R-multiple (strictly positive when present).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::decimal_wire::option"
    )]
    #[schemars(with = "Option<String>")]
    pub r_multiple: Option<Decimal>,
}

impl PartialTranche {
    /// Validated constructor for [`PartialTranche`].
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `label` is empty/whitespace,
    /// `allocation_fraction` is not in `(0, 1]`, or `r_multiple` is `Some(r)` with `r <= 0`.
    pub fn try_new(
        label: impl Into<String>,
        allocation_fraction: Decimal,
        r_multiple: Option<Decimal>,
    ) -> Result<Self, CoreError> {
        let label = label.into();
        let trimmed = label.trim();
        if trimmed.is_empty() {
            return Err(CoreError::Validation(
                "partial tranche label must be non-empty".to_string(),
            ));
        }
        if allocation_fraction <= Decimal::ZERO || allocation_fraction > Decimal::ONE {
            return Err(CoreError::Validation(format!(
                "partial tranche allocation_fraction must be in (0, 1]: {allocation_fraction}"
            )));
        }
        if let Some(r) = r_multiple
            && r <= Decimal::ZERO
        {
            return Err(CoreError::Validation(format!(
                "partial tranche r_multiple must be strictly positive: {r}"
            )));
        }
        Ok(Self {
            label: trimmed.to_string(),
            allocation_fraction,
            r_multiple,
        })
    }
}

/// Multi-tranche entry and exit ladder specification.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PartialLadderSpec {
    /// Entry tranches (sum of `allocation_fraction` <= 1).
    pub entry_tranches: Vec<PartialTranche>,
    /// Exit tranches (sum of `allocation_fraction` <= 1, `r_multiple` strictly increasing).
    pub exit_tranches: Vec<PartialTranche>,
}

impl PartialLadderSpec {
    /// Validated constructor for [`PartialLadderSpec`].
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when:
    /// - both `entry_tranches` and `exit_tranches` are empty
    /// - sum of `entry_tranches` `allocation_fraction` exceeds `1`
    /// - sum of `exit_tranches` `allocation_fraction` exceeds `1`
    /// - `exit_tranches` with `Some(r)` are not strictly increasing in `r_multiple`
    pub fn try_new(
        entry_tranches: Vec<PartialTranche>,
        exit_tranches: Vec<PartialTranche>,
    ) -> Result<Self, CoreError> {
        if entry_tranches.is_empty() && exit_tranches.is_empty() {
            return Err(CoreError::Validation(
                "partial ladder must have at least one entry or exit tranche".to_string(),
            ));
        }
        let entry_sum = entry_tranches
            .iter()
            .try_fold(Decimal::ZERO, |acc, t| {
                acc.checked_add(t.allocation_fraction)
            })
            .ok_or_else(|| {
                CoreError::Validation("entry tranche allocation overflow".to_string())
            })?;
        if entry_sum > Decimal::ONE {
            return Err(CoreError::Validation(format!(
                "entry tranche allocation_fraction sum exceeds 1: {entry_sum}"
            )));
        }
        let exit_sum = exit_tranches
            .iter()
            .try_fold(Decimal::ZERO, |acc, t| {
                acc.checked_add(t.allocation_fraction)
            })
            .ok_or_else(|| CoreError::Validation("exit tranche allocation overflow".to_string()))?;
        if exit_sum > Decimal::ONE {
            return Err(CoreError::Validation(format!(
                "exit tranche allocation_fraction sum exceeds 1: {exit_sum}"
            )));
        }
        let mut prev_r: Option<Decimal> = None;
        for tranche in &exit_tranches {
            if let Some(r) = tranche.r_multiple {
                if let Some(prev) = prev_r
                    && r <= prev
                {
                    return Err(CoreError::Validation(format!(
                        "exit tranche r_multiple must be strictly increasing: {r} <= {prev}"
                    )));
                }
                prev_r = Some(r);
            }
        }
        Ok(Self {
            entry_tranches,
            exit_tranches,
        })
    }
}

/// A validated intent to open or adjust a position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PositionIntent {
    /// The instrument.
    pub instrument: InstrumentId,
    /// Intended side.
    pub side: OrderSide,
    /// Intended quantity (strictly positive).
    pub quantity: Quantity,
    /// Maximum capital at risk.
    pub risk_cap: Money,
    /// Maximum fraction of available capital to deploy, in `0..=1`.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub max_fraction: Decimal,
    /// Optional stop invalidation mode.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_invalidation: Option<StopInvalidationMode>,
    /// Optional stop edge semantic kind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_edge: Option<StopEdgeKind>,
    /// Optional partial entry/exit ladder specification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub partial_ladder: Option<PartialLadderSpec>,
    /// Optional planned entry price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entry_price: Option<Price>,
    /// Optional planned stop-loss price.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_loss: Option<Price>,
}

impl PositionIntent {
    /// Validated constructor (delegates to [`Self::try_new`]).
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `quantity` is not strictly
    /// positive or `max_fraction` is outside `0..=1`.
    pub fn new(
        instrument: InstrumentId,
        side: OrderSide,
        quantity: Quantity,
        risk_cap: Money,
        max_fraction: Decimal,
    ) -> Result<Self, CoreError> {
        Self::try_new(instrument, side, quantity, risk_cap, max_fraction)
    }

    /// Canonical validated constructor.
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] when `quantity` is not strictly
    /// positive or `max_fraction` is outside `0..=1`.
    pub fn try_new(
        instrument: InstrumentId,
        side: OrderSide,
        quantity: Quantity,
        risk_cap: Money,
        max_fraction: Decimal,
    ) -> Result<Self, CoreError> {
        if !quantity.is_positive() {
            return Err(CoreError::Validation(
                "position quantity must be strictly positive".to_string(),
            ));
        }
        if !(Decimal::ZERO..=Decimal::ONE).contains(&max_fraction) {
            return Err(CoreError::Validation(format!(
                "position max_fraction must be in 0..=1: {max_fraction}"
            )));
        }
        Ok(Self {
            instrument,
            side,
            quantity,
            risk_cap,
            max_fraction,
            stop_invalidation: None,
            stop_edge: None,
            partial_ladder: None,
            entry_price: None,
            stop_loss: None,
        })
    }

    /// Attach a stop invalidation mode.
    #[must_use]
    pub fn with_stop_invalidation(mut self, mode: StopInvalidationMode) -> Self {
        self.stop_invalidation = Some(mode);
        self
    }

    /// Attach a stop edge kind.
    #[must_use]
    pub fn with_stop_edge(mut self, edge: StopEdgeKind) -> Self {
        self.stop_edge = Some(edge);
        self
    }

    /// Attach a partial entry/exit ladder specification.
    #[must_use]
    pub fn with_partial_ladder(mut self, ladder: PartialLadderSpec) -> Self {
        self.partial_ladder = Some(ladder);
        self
    }

    /// Attach a planned entry price.
    #[must_use]
    pub fn with_entry_price(mut self, entry_price: Price) -> Self {
        self.entry_price = Some(entry_price);
        self
    }

    /// Attach a planned stop-loss price.
    #[must_use]
    pub fn with_stop_loss(mut self, stop_loss: Price) -> Self {
        self.stop_loss = Some(stop_loss);
        self
    }
}
