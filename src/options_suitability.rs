//! Options capital-suitability grammar.
//!
//! L0 owns the closed verdict grammar and pure ratio helpers only; the policy
//! gate lives in tantra-risk (plan 0004 / gap 0016 `OptionsSuitabilityGate`).
//! Cites tantra-core gap 0012 / plan 0007.

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::types::Money;

/// Machine-readable reason a candidate is conditional or refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SuitabilityReasonCode {
    /// Available capital is too small for any position.
    InsufficientCapital,
    /// Required margin exceeds available capital.
    MarginExceedsCapital,
    /// One lot's premium exceeds available capital.
    LotCostExceedsCapital,
    /// Round-trip fees consume an excessive share of notional.
    FeeDragExcessive,
    /// Maximum loss exceeds the loss budget.
    MaxLossExceedsBudget,
    /// Breakeven is further than the IV-implied expected move.
    BreakevenBeyondExpectedMove,
    /// Time decay per day is excessive relative to premium.
    ThetaDecayExcessive,
    /// Contract liquidity is insufficient.
    IlliquidContract,
    /// Payoff has undefined (unbounded) downside.
    UndefinedRisk,
    /// Required reference data was unavailable (fail-closed).
    ReferenceDataUnavailable,
}

/// A reason with human-readable detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SuitabilityReason {
    /// Machine-readable code.
    pub code: SuitabilityReasonCode,
    /// Human-readable detail.
    pub detail: String,
}

/// Outcome of an options suitability check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "verdict",
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "SuitabilityVerdictRaw"
)]
pub enum SuitabilityVerdict {
    /// Fully suitable.
    Suitable,
    /// Suitable with warnings.
    Conditional {
        /// Non-empty warnings.
        warnings: Vec<SuitabilityReason>,
    },
    /// Refused.
    Refused {
        /// Non-empty refusal reasons.
        reasons: Vec<SuitabilityReason>,
    },
}

/// Unvalidated wire mirror of [`SuitabilityVerdict`], so a standalone
/// deserialize rejects empty warning/reason lists.
#[derive(Deserialize)]
#[serde(tag = "verdict", rename_all = "snake_case", deny_unknown_fields)]
enum SuitabilityVerdictRaw {
    Suitable,
    Conditional { warnings: Vec<SuitabilityReason> },
    Refused { reasons: Vec<SuitabilityReason> },
}

impl TryFrom<SuitabilityVerdictRaw> for SuitabilityVerdict {
    type Error = CoreError;

    fn try_from(raw: SuitabilityVerdictRaw) -> Result<Self, Self::Error> {
        let verdict = match raw {
            SuitabilityVerdictRaw::Suitable => Self::Suitable,
            SuitabilityVerdictRaw::Conditional { warnings } => Self::Conditional { warnings },
            SuitabilityVerdictRaw::Refused { reasons } => Self::Refused { reasons },
        };
        verdict.validate()?;
        Ok(verdict)
    }
}

impl SuitabilityVerdict {
    /// True when refused.
    pub fn is_refused(&self) -> bool {
        matches!(self, Self::Refused { .. })
    }

    /// True when fully suitable.
    pub fn is_suitable(&self) -> bool {
        matches!(self, Self::Suitable)
    }

    /// Validates that Conditional/Refused carry at least one reason.
    ///
    /// # Errors
    /// [`CoreError::Validation`] on an empty list.
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::Suitable => Ok(()),
            Self::Conditional { warnings } if warnings.is_empty() => Err(CoreError::Validation(
                "conditional verdict requires at least one warning".into(),
            )),
            Self::Refused { reasons } if reasons.is_empty() => Err(CoreError::Validation(
                "refused verdict requires at least one reason".into(),
            )),
            _ => Ok(()),
        }
    }

    fn has_capital_refusal(&self) -> bool {
        match self {
            Self::Refused { reasons } => reasons.iter().any(|r| {
                matches!(
                    r.code,
                    SuitabilityReasonCode::InsufficientCapital
                        | SuitabilityReasonCode::MarginExceedsCapital
                        | SuitabilityReasonCode::LotCostExceedsCapital
                )
            }),
            _ => false,
        }
    }
}

/// Unvalidated input for [`OptionsCapitalCheck`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OptionsCapitalCheckParts {
    /// Capital available to the user.
    pub available_capital: Money,
    /// Premium (long) or margin (short) required.
    pub required_premium_or_margin: Money,
    /// Estimated round-trip fees.
    pub round_trip_fees: Money,
    /// Fee drag in basis points of notional.
    #[serde(with = "crate::decimal_wire")]
    pub fee_drag_bps: Decimal,
    /// Maximum loss (non-negative magnitude).
    pub max_loss: Money,
    /// Maximum loss as percent of capital.
    #[serde(with = "crate::decimal_wire")]
    pub max_loss_pct_of_capital: Decimal,
    /// Move needed to break even, percent.
    #[serde(with = "crate::decimal_wire")]
    pub breakeven_move_pct: Decimal,
    /// IV-implied 1-sigma expected move, percent.
    #[serde(with = "crate::decimal_wire")]
    pub iv_expected_move_1sigma_pct: Decimal,
    /// Theta per day (any sign).
    pub theta_per_day: Money,
    /// Verdict.
    pub verdict: SuitabilityVerdict,
    /// Contract lot size (gap 0013).
    #[serde(default)]
    pub lot_size: Option<u32>,
    /// Cost of one lot.
    #[serde(default)]
    pub lot_cost: Option<Money>,
    /// SPAN margin component.
    #[serde(default)]
    pub span_margin: Option<Money>,
    /// Exposure margin component.
    #[serde(default)]
    pub exposure_margin: Option<Money>,
    /// Margin benefit from spread hedging.
    #[serde(default)]
    pub spread_hedge_benefit: Option<Money>,
}

/// Validated capital-suitability check for an options candidate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "OptionsCapitalCheckParts", deny_unknown_fields)]
pub struct OptionsCapitalCheck {
    available_capital: Money,
    required_premium_or_margin: Money,
    round_trip_fees: Money,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    fee_drag_bps: Decimal,
    max_loss: Money,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    max_loss_pct_of_capital: Decimal,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    breakeven_move_pct: Decimal,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    iv_expected_move_1sigma_pct: Decimal,
    theta_per_day: Money,
    verdict: SuitabilityVerdict,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lot_size: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lot_cost: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    span_margin: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exposure_margin: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    spread_hedge_benefit: Option<Money>,
}

impl TryFrom<OptionsCapitalCheckParts> for OptionsCapitalCheck {
    type Error = CoreError;
    fn try_from(parts: OptionsCapitalCheckParts) -> Result<Self, Self::Error> {
        Self::try_new(parts)
    }
}

fn non_negative(name: &str, v: Decimal) -> Result<(), CoreError> {
    if v < Decimal::ZERO {
        return Err(CoreError::Validation(format!("{name} must be >= 0")));
    }
    Ok(())
}

impl OptionsCapitalCheck {
    /// Validates and builds the check.
    ///
    /// # Errors
    /// [`CoreError::CurrencyMismatch`] / [`CoreError::Validation`] on any
    /// invariant violation, including a non-refused verdict when required
    /// capital exceeds available capital (fail-closed).
    pub fn try_new(parts: OptionsCapitalCheckParts) -> Result<Self, CoreError> {
        let cur = parts.available_capital.currency();
        for m in [
            parts.required_premium_or_margin,
            parts.round_trip_fees,
            parts.max_loss,
            parts.theta_per_day,
        ] {
            if m.currency() != cur {
                return Err(CoreError::CurrencyMismatch {
                    left: cur,
                    right: m.currency(),
                });
            }
        }
        for (name, m) in [
            ("lot_cost", parts.lot_cost),
            ("span_margin", parts.span_margin),
            ("exposure_margin", parts.exposure_margin),
            ("spread_hedge_benefit", parts.spread_hedge_benefit),
        ] {
            if let Some(m) = m {
                if m.currency() != cur {
                    return Err(CoreError::CurrencyMismatch {
                        left: cur,
                        right: m.currency(),
                    });
                }
                non_negative(name, m.amount())?;
            }
        }
        if parts.lot_size == Some(0) {
            return Err(CoreError::Validation("lot_size must be >= 1".into()));
        }
        non_negative("available_capital", parts.available_capital.amount())?;
        non_negative(
            "required_premium_or_margin",
            parts.required_premium_or_margin.amount(),
        )?;
        non_negative("round_trip_fees", parts.round_trip_fees.amount())?;
        non_negative("max_loss", parts.max_loss.amount())?;
        non_negative("fee_drag_bps", parts.fee_drag_bps)?;
        non_negative("max_loss_pct_of_capital", parts.max_loss_pct_of_capital)?;
        non_negative("breakeven_move_pct", parts.breakeven_move_pct)?;
        non_negative(
            "iv_expected_move_1sigma_pct",
            parts.iv_expected_move_1sigma_pct,
        )?;
        parts.verdict.validate()?;
        if parts.required_premium_or_margin.amount() > parts.available_capital.amount()
            && !parts.verdict.has_capital_refusal()
        {
            return Err(CoreError::Validation(
                "required capital exceeds available capital: verdict must be refused with a capital reason"
                    .into(),
            ));
        }
        Ok(Self {
            available_capital: parts.available_capital,
            required_premium_or_margin: parts.required_premium_or_margin,
            round_trip_fees: parts.round_trip_fees,
            fee_drag_bps: parts.fee_drag_bps,
            max_loss: parts.max_loss,
            max_loss_pct_of_capital: parts.max_loss_pct_of_capital,
            breakeven_move_pct: parts.breakeven_move_pct,
            iv_expected_move_1sigma_pct: parts.iv_expected_move_1sigma_pct,
            theta_per_day: parts.theta_per_day,
            verdict: parts.verdict,
            lot_size: parts.lot_size,
            lot_cost: parts.lot_cost,
            span_margin: parts.span_margin,
            exposure_margin: parts.exposure_margin,
            spread_hedge_benefit: parts.spread_hedge_benefit,
        })
    }

    /// Contract lot size.
    pub fn lot_size(&self) -> Option<u32> {
        self.lot_size
    }
    /// Cost of one lot.
    pub fn lot_cost(&self) -> Option<Money> {
        self.lot_cost
    }
    /// SPAN margin component.
    pub fn span_margin(&self) -> Option<Money> {
        self.span_margin
    }
    /// Exposure margin component.
    pub fn exposure_margin(&self) -> Option<Money> {
        self.exposure_margin
    }
    /// Spread hedge margin benefit.
    pub fn spread_hedge_benefit(&self) -> Option<Money> {
        self.spread_hedge_benefit
    }

    /// Available capital.
    pub fn available_capital(&self) -> Money {
        self.available_capital
    }
    /// Required premium or margin.
    pub fn required_premium_or_margin(&self) -> Money {
        self.required_premium_or_margin
    }
    /// Round-trip fees.
    pub fn round_trip_fees(&self) -> Money {
        self.round_trip_fees
    }
    /// Fee drag in basis points.
    pub fn fee_drag_bps(&self) -> Decimal {
        self.fee_drag_bps
    }
    /// Maximum loss.
    pub fn max_loss(&self) -> Money {
        self.max_loss
    }
    /// Maximum loss as percent of capital.
    pub fn max_loss_pct_of_capital(&self) -> Decimal {
        self.max_loss_pct_of_capital
    }
    /// Breakeven move percent.
    pub fn breakeven_move_pct(&self) -> Decimal {
        self.breakeven_move_pct
    }
    /// IV-implied 1-sigma expected move percent.
    pub fn iv_expected_move_1sigma_pct(&self) -> Decimal {
        self.iv_expected_move_1sigma_pct
    }
    /// Theta per day.
    pub fn theta_per_day(&self) -> Money {
        self.theta_per_day
    }
    /// Verdict.
    pub fn verdict(&self) -> &SuitabilityVerdict {
        &self.verdict
    }
}

/// Fee drag in basis points: `fees / notional * 10000`.
///
/// # Errors
/// Currency mismatch, non-positive notional, or overflow.
pub fn fee_drag_bps(round_trip_fees: Money, notional: Money) -> Result<Decimal, CoreError> {
    ratio(round_trip_fees, notional, Decimal::from(10_000))
}

/// `part / whole * 100`.
///
/// # Errors
/// Currency mismatch, non-positive `whole`, or overflow.
pub fn pct_of(part: Money, whole: Money) -> Result<Decimal, CoreError> {
    ratio(part, whole, Decimal::ONE_HUNDRED)
}

fn ratio(part: Money, whole: Money, scale: Decimal) -> Result<Decimal, CoreError> {
    if part.currency() != whole.currency() {
        return Err(CoreError::CurrencyMismatch {
            left: part.currency(),
            right: whole.currency(),
        });
    }
    if whole.amount() <= Decimal::ZERO {
        return Err(CoreError::Validation("denominator must be > 0".into()));
    }
    part.amount()
        .checked_div(whole.amount())
        .and_then(|r| r.checked_mul(scale))
        .ok_or_else(|| CoreError::Validation("ratio overflow".into()))
}
