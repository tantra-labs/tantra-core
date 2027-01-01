//! Capital-deployment policy: base contributions, dry-powder reserve and
//! dip-triggered tranches (tantra-core gap 0026 item 2).
//!
//! Convention: every `*_pct` field is in percent points (3 = 3%).

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::InstrumentId;
use crate::cashflow::ContributionCadence;
use crate::classification::IndexId;
use crate::error::CoreError;
use crate::extension::ExtensionId;
use crate::types::Money;

/// Maximum dip tiers in one policy.
pub const MAX_DIP_TIERS: usize = 16;

fn verr<T>(msg: impl Into<String>) -> Result<T, CoreError> {
    Err(CoreError::Validation(msg.into()))
}

fn in_pct_open_low(v: Decimal) -> bool {
    v > Decimal::ZERO && v <= Decimal::from(100)
}

/// Observable that a dip tier thresholds on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DipMetric {
    /// Peak-to-trough % drawdown of the policy benchmark.
    BenchmarkDrawdownPct {
        /// Lookback window in sessions; `None` = full history.
        #[serde(default)]
        lookback_sessions: Option<u32>,
    },
    /// Equal-weight universe drawdown %.
    UniverseDrawdownPct {
        /// Lookback window in sessions; `None` = full history.
        #[serde(default)]
        lookback_sessions: Option<u32>,
    },
    /// INDIAVIX level.
    VixLevel,
    /// % rise of INDIAVIX over the lookback.
    VixSurgePct {
        /// Lookback window in sessions.
        lookback_sessions: u32,
    },
    /// Benchmark RSI(period) at or below the threshold.
    RsiBelow {
        /// RSI period.
        period: u16,
    },
    /// % the benchmark close is below its SMA(period).
    BelowSmaPct {
        /// SMA period.
        period: u16,
    },
    /// % of universe names above their SMA(period).
    BreadthAboveSmaPct {
        /// SMA period.
        period: u16,
    },
}

/// Which side of the threshold counts as a breach.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum TriggerDirection {
    /// Breached when observed >= threshold.
    AtOrAbove,
    /// Breached when observed <= threshold.
    AtOrBelow,
}

impl DipMetric {
    /// Breach direction for this metric.
    #[must_use]
    pub fn direction(&self) -> TriggerDirection {
        match self {
            Self::RsiBelow { .. } | Self::BreadthAboveSmaPct { .. } => TriggerDirection::AtOrBelow,
            _ => TriggerDirection::AtOrAbove,
        }
    }

    /// True when the metric is computed on the policy benchmark.
    #[must_use]
    pub fn uses_benchmark(&self) -> bool {
        matches!(
            self,
            Self::BenchmarkDrawdownPct { .. } | Self::RsiBelow { .. } | Self::BelowSmaPct { .. }
        )
    }

    /// Upper bound on the threshold: 100 for bounded percent metrics, none for the VIX level and
    /// the VIX surge (a surge can exceed 100%).
    fn threshold_max(&self) -> Option<Decimal> {
        match self {
            Self::VixLevel | Self::VixSurgePct { .. } => None,
            _ => Some(Decimal::from(100)),
        }
    }

    /// Rejects zero periods and lookbacks.
    fn validate_params(&self) -> Result<(), CoreError> {
        let zero = match self {
            Self::BenchmarkDrawdownPct { lookback_sessions }
            | Self::UniverseDrawdownPct { lookback_sessions } => *lookback_sessions == Some(0),
            Self::VixSurgePct { lookback_sessions } => *lookback_sessions == 0,
            Self::RsiBelow { period }
            | Self::BelowSmaPct { period }
            | Self::BreadthAboveSmaPct { period } => *period == 0,
            Self::VixLevel => false,
        };
        if zero {
            return verr("dip metric period/lookback must be >= 1");
        }
        Ok(())
    }
}

/// How much one triggered tier deploys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum TrancheSize {
    /// Multiple of the base contribution, in `(0, 100]`; requires a base.
    BaseMultiple {
        /// The multiple.
        #[serde(with = "crate::decimal_wire")]
        #[schemars(with = "String")]
        multiple: Decimal,
    },
    /// Percent of available dry powder, in `(0, 100]`.
    ReservePct {
        /// The percent.
        #[serde(with = "crate::decimal_wire")]
        #[schemars(with = "String")]
        pct: Decimal,
    },
}

/// Unvalidated parts of a [`DipTriggerSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DipTriggerSpecParts {
    /// Observable.
    pub metric: DipMetric,
    /// Threshold (`>= 0`; pct metrics `<= 100`).
    #[serde(with = "crate::decimal_wire")]
    pub threshold: Decimal,
    /// Tranche size.
    pub tranche: TrancheSize,
    /// Sessions to wait after firing.
    #[serde(default)]
    pub cooldown_sessions: u32,
    /// Extra drop required to re-fire within a drawdown (`>= 0`).
    #[serde(default, with = "crate::decimal_wire::option")]
    pub min_incremental_drop_pct: Option<Decimal>,
}

/// One validated dip tier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "DipTriggerSpecParts", deny_unknown_fields)]
pub struct DipTriggerSpec {
    metric: DipMetric,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    threshold: Decimal,
    tranche: TrancheSize,
    #[serde(default)]
    cooldown_sessions: u32,
    #[serde(default, with = "crate::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    min_incremental_drop_pct: Option<Decimal>,
}

impl TryFrom<DipTriggerSpecParts> for DipTriggerSpec {
    type Error = CoreError;

    fn try_from(p: DipTriggerSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl DipTriggerSpec {
    /// Validate and build a tier.
    ///
    /// # Errors
    /// `CoreError::Validation` on out-of-range threshold, tranche or drop.
    pub fn try_new(p: DipTriggerSpecParts) -> Result<Self, CoreError> {
        p.metric.validate_params()?;
        if matches!(p.metric, DipMetric::VixLevel) {
            if p.threshold <= Decimal::ZERO {
                return verr("VIX level threshold must be > 0");
            }
        } else if p.threshold < Decimal::ZERO {
            return verr("dip threshold must be >= 0");
        }
        if p.metric
            .threshold_max()
            .is_some_and(|max| p.threshold > max)
        {
            return verr("dip threshold must be <= 100 for bounded percent metrics");
        }
        match p.tranche {
            TrancheSize::BaseMultiple { multiple } if !in_pct_open_low(multiple) => {
                return verr("tranche base multiple must be in (0, 100]");
            }
            TrancheSize::ReservePct { pct } if !in_pct_open_low(pct) => {
                return verr("tranche reserve pct must be in (0, 100]");
            }
            _ => {}
        }
        if p.min_incremental_drop_pct
            .is_some_and(|d| d < Decimal::ZERO)
        {
            return verr("min_incremental_drop_pct must be >= 0");
        }
        Ok(Self {
            metric: p.metric,
            threshold: p.threshold,
            tranche: p.tranche,
            cooldown_sessions: p.cooldown_sessions,
            min_incremental_drop_pct: p.min_incremental_drop_pct,
        })
    }

    /// Observable.
    #[must_use]
    pub fn metric(&self) -> DipMetric {
        self.metric
    }
    /// Threshold.
    #[must_use]
    pub fn threshold(&self) -> Decimal {
        self.threshold
    }
    /// Tranche size.
    #[must_use]
    pub fn tranche(&self) -> TrancheSize {
        self.tranche
    }
    /// Cooldown in sessions.
    #[must_use]
    pub fn cooldown_sessions(&self) -> u32 {
        self.cooldown_sessions
    }
    /// Minimum incremental drop before re-firing.
    #[must_use]
    pub fn min_incremental_drop_pct(&self) -> Option<Decimal> {
        self.min_incremental_drop_pct
    }

    /// Whether `observed` breaches the threshold (inclusive).
    #[must_use]
    pub fn is_breached(&self, observed: Decimal) -> bool {
        match self.metric.direction() {
            TriggerDirection::AtOrAbove => observed >= self.threshold,
            TriggerDirection::AtOrBelow => observed <= self.threshold,
        }
    }
}

/// Regular base contribution.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "BaseContributionRaw", deny_unknown_fields)]
pub struct BaseContribution {
    /// Amount per period (`> 0`).
    pub amount: Money,
    /// Contribution cadence.
    pub cadence: ContributionCadence,
}

/// Portion of each base contribution held back as dry powder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "DryPowderReserveRaw", deny_unknown_fields)]
pub struct DryPowderReserve {
    /// Percent of each base contribution held back, in `(0, 100]`.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub reserve_pct: Decimal,
    /// Where reserve cash is parked (e.g. `NSE:LIQUIDBEES`).
    #[serde(default)]
    pub parking_instrument: Option<InstrumentId>,
}

/// Spending limits on deployment.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "DeploymentBudgetRaw", deny_unknown_fields)]
pub struct DeploymentBudget {
    /// Monthly deployment cap (`> 0`).
    #[serde(default)]
    pub max_deployment_per_month: Option<Money>,
    /// Cash never to deploy below (`>= 0`).
    #[serde(default)]
    pub min_cash_floor: Option<Money>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BaseContributionRaw {
    amount: Money,
    cadence: ContributionCadence,
}

impl TryFrom<BaseContributionRaw> for BaseContribution {
    type Error = CoreError;

    fn try_from(raw: BaseContributionRaw) -> Result<Self, Self::Error> {
        let value = Self {
            amount: raw.amount,
            cadence: raw.cadence,
        };
        value.validate()?;
        Ok(value)
    }
}

impl BaseContribution {
    /// Check the amount is positive.
    ///
    /// # Errors
    /// `CoreError::Validation` when the amount is not `> 0`.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.amount.amount() <= Decimal::ZERO {
            return verr("base contribution amount must be > 0");
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DryPowderReserveRaw {
    #[serde(with = "crate::decimal_wire")]
    reserve_pct: Decimal,
    #[serde(default)]
    parking_instrument: Option<InstrumentId>,
}

impl TryFrom<DryPowderReserveRaw> for DryPowderReserve {
    type Error = CoreError;

    fn try_from(raw: DryPowderReserveRaw) -> Result<Self, Self::Error> {
        let value = Self {
            reserve_pct: raw.reserve_pct,
            parking_instrument: raw.parking_instrument,
        };
        value.validate()?;
        Ok(value)
    }
}

impl DryPowderReserve {
    /// Check `reserve_pct` is in `(0, 100]`.
    ///
    /// # Errors
    /// `CoreError::Validation` when out of range.
    pub fn validate(&self) -> Result<(), CoreError> {
        if !in_pct_open_low(self.reserve_pct) {
            return verr("reserve_pct must be in (0, 100]");
        }
        Ok(())
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct DeploymentBudgetRaw {
    #[serde(default)]
    max_deployment_per_month: Option<Money>,
    #[serde(default)]
    min_cash_floor: Option<Money>,
}

impl TryFrom<DeploymentBudgetRaw> for DeploymentBudget {
    type Error = CoreError;

    fn try_from(raw: DeploymentBudgetRaw) -> Result<Self, Self::Error> {
        let value = Self {
            max_deployment_per_month: raw.max_deployment_per_month,
            min_cash_floor: raw.min_cash_floor,
        };
        value.validate()?;
        Ok(value)
    }
}

impl DeploymentBudget {
    /// Check the monthly cap is `> 0`, the floor `>= 0`, and both share a currency.
    ///
    /// # Errors
    /// `CoreError::Validation` / `CoreError::CurrencyMismatch`.
    pub fn validate(&self) -> Result<(), CoreError> {
        if let Some(m) = &self.max_deployment_per_month
            && m.amount() <= Decimal::ZERO
        {
            return verr("max_deployment_per_month must be > 0");
        }
        if let Some(m) = &self.min_cash_floor
            && m.amount() < Decimal::ZERO
        {
            return verr("min_cash_floor must be >= 0");
        }
        if let (Some(a), Some(b)) = (&self.max_deployment_per_month, &self.min_cash_floor)
            && a.currency() != b.currency()
        {
            return Err(CoreError::CurrencyMismatch {
                left: a.currency(),
                right: b.currency(),
            });
        }
        Ok(())
    }
}

/// Deployment style implied by a policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DeploymentMode {
    /// Base contributions only.
    CalendarSip,
    /// Dip tiers only.
    DipTriggered,
    /// Both.
    Hybrid,
}

/// Unvalidated parts of a [`CapitalDeploymentPolicy`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CapitalDeploymentPolicyParts {
    /// Base contribution.
    #[serde(default)]
    pub base: Option<BaseContribution>,
    /// Dry-powder reserve.
    #[serde(default)]
    pub reserve: Option<DryPowderReserve>,
    /// Dip tiers.
    #[serde(default)]
    pub tiers: Vec<DipTriggerSpec>,
    /// Benchmark for benchmark-based metrics.
    #[serde(default)]
    pub benchmark: Option<InstrumentId>,
    /// Budget limits.
    #[serde(default)]
    pub budget: DeploymentBudget,
}

/// Validated capital-deployment policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "CapitalDeploymentPolicyParts", deny_unknown_fields)]
pub struct CapitalDeploymentPolicy {
    #[serde(default)]
    base: Option<BaseContribution>,
    #[serde(default)]
    reserve: Option<DryPowderReserve>,
    #[serde(default)]
    tiers: Vec<DipTriggerSpec>,
    #[serde(default)]
    benchmark: Option<InstrumentId>,
    #[serde(default)]
    budget: DeploymentBudget,
}

impl TryFrom<CapitalDeploymentPolicyParts> for CapitalDeploymentPolicy {
    type Error = CoreError;

    fn try_from(p: CapitalDeploymentPolicyParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl CapitalDeploymentPolicy {
    /// Validate and build a policy.
    ///
    /// # Errors
    /// `CoreError::Validation` / `CoreError::CurrencyMismatch` on any
    /// invariant violation.
    pub fn try_new(p: CapitalDeploymentPolicyParts) -> Result<Self, CoreError> {
        if p.base.is_none() && p.tiers.is_empty() {
            return verr("policy needs a base contribution or at least one dip tier");
        }
        if p.tiers.len() > MAX_DIP_TIERS {
            return verr(format!("at most {MAX_DIP_TIERS} dip tiers allowed"));
        }
        if p.reserve.is_some() && p.base.is_none() {
            return verr("reserve requires a base contribution");
        }
        if let Some(r) = &p.reserve {
            r.validate()?;
        }
        p.budget.validate()?;
        for t in &p.tiers {
            if matches!(t.tranche, TrancheSize::BaseMultiple { .. }) && p.base.is_none() {
                return verr("base_multiple tranche requires a base contribution");
            }
            if t.metric.uses_benchmark() && p.benchmark.is_none() {
                return verr("benchmark metric requires a benchmark instrument");
            }
        }
        for (i, a) in p.tiers.iter().enumerate() {
            if p.tiers[i + 1..]
                .iter()
                .any(|b| a.metric == b.metric && a.threshold == b.threshold)
            {
                return verr("duplicate dip tier (same metric and threshold)");
            }
        }
        let mut currency = None;
        let mut check = |m: &Money| -> Result<(), CoreError> {
            match currency {
                None => currency = Some(m.currency()),
                Some(c) if c != m.currency() => {
                    return Err(CoreError::CurrencyMismatch {
                        left: c,
                        right: m.currency(),
                    });
                }
                Some(_) => {}
            }
            Ok(())
        };
        if let Some(b) = &p.base {
            b.validate()?;
            check(&b.amount)?;
        }
        if let Some(m) = &p.budget.max_deployment_per_month {
            check(m)?;
        }
        if let Some(m) = &p.budget.min_cash_floor {
            check(m)?;
        }
        Ok(Self {
            base: p.base,
            reserve: p.reserve,
            tiers: p.tiers,
            benchmark: p.benchmark,
            budget: p.budget,
        })
    }

    /// Base contribution.
    #[must_use]
    pub fn base(&self) -> Option<&BaseContribution> {
        self.base.as_ref()
    }
    /// Dry-powder reserve.
    #[must_use]
    pub fn reserve(&self) -> Option<&DryPowderReserve> {
        self.reserve.as_ref()
    }
    /// Dip tiers.
    #[must_use]
    pub fn tiers(&self) -> &[DipTriggerSpec] {
        &self.tiers
    }
    /// Benchmark instrument.
    #[must_use]
    pub fn benchmark(&self) -> Option<&InstrumentId> {
        self.benchmark.as_ref()
    }
    /// Budget limits.
    #[must_use]
    pub fn budget(&self) -> &DeploymentBudget {
        &self.budget
    }

    /// Deployment style implied by the configured parts.
    #[must_use]
    pub fn mode(&self) -> DeploymentMode {
        match (self.base.is_some(), self.tiers.is_empty()) {
            (true, true) => DeploymentMode::CalendarSip,
            (false, _) => DeploymentMode::DipTriggered,
            (true, false) => DeploymentMode::Hybrid,
        }
    }
}

/// Ranking factor for factor-weighted selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum FactorKey {
    /// Price momentum.
    Momentum,
    /// Low realised volatility.
    LowVolatility,
    /// Quality score.
    Quality,
    /// Dip pullback.
    DipPullback,
}

/// One explicit target weight.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "TargetWeightRaw", deny_unknown_fields)]
pub struct TargetWeight {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Weight in percent points (`> 0`).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub weight_pct: Decimal,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TargetWeightRaw {
    instrument: InstrumentId,
    #[serde(with = "crate::decimal_wire")]
    weight_pct: Decimal,
}

impl TryFrom<TargetWeightRaw> for TargetWeight {
    type Error = CoreError;

    fn try_from(raw: TargetWeightRaw) -> Result<Self, Self::Error> {
        let value = Self {
            instrument: raw.instrument,
            weight_pct: raw.weight_pct,
        };
        value.validate()?;
        Ok(value)
    }
}

impl TargetWeight {
    /// Check the weight is `> 0`.
    ///
    /// # Errors
    /// `CoreError::Validation` when the weight is not positive.
    pub fn validate(&self) -> Result<(), CoreError> {
        if self.weight_pct <= Decimal::ZERO {
            return verr("each target weight must be > 0");
        }
        Ok(())
    }
}

/// How deployed capital is weighted across the universe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "WeightingModelSpecRaw"
)]
pub enum WeightingModelSpec {
    /// Equal weight across the lot pool.
    EqualWeightLotPool,
    /// Follow an index's constituent weights.
    IndexConstituentWeight {
        /// Index to follow.
        index: IndexId,
    },
    /// Top-N by factor rank.
    FactorRankTopN {
        /// Ranking factor.
        factor: FactorKey,
        /// Names to hold (`>= 1`).
        top_n: u16,
        /// Lookback in sessions (`>= 1`).
        lookback_sessions: u32,
    },
    /// Explicit weights summing to exactly 100.
    TargetWeights {
        /// The weights.
        weights: Vec<TargetWeight>,
    },
    /// User-Python allocator extension; its manifest kind must be
    /// `Allocator` (checked at L3, not here).
    Extension {
        /// Allocator extension id.
        extension_id: ExtensionId,
    },
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum WeightingModelSpecRaw {
    EqualWeightLotPool,
    IndexConstituentWeight {
        index: IndexId,
    },
    FactorRankTopN {
        factor: FactorKey,
        top_n: u16,
        lookback_sessions: u32,
    },
    TargetWeights {
        weights: Vec<TargetWeight>,
    },
    Extension {
        extension_id: ExtensionId,
    },
}

impl TryFrom<WeightingModelSpecRaw> for WeightingModelSpec {
    type Error = CoreError;

    fn try_from(raw: WeightingModelSpecRaw) -> Result<Self, Self::Error> {
        let spec = match raw {
            WeightingModelSpecRaw::EqualWeightLotPool => Self::EqualWeightLotPool,
            WeightingModelSpecRaw::IndexConstituentWeight { index } => {
                Self::IndexConstituentWeight { index }
            }
            WeightingModelSpecRaw::FactorRankTopN {
                factor,
                top_n,
                lookback_sessions,
            } => Self::FactorRankTopN {
                factor,
                top_n,
                lookback_sessions,
            },
            WeightingModelSpecRaw::TargetWeights { weights } => Self::TargetWeights { weights },
            WeightingModelSpecRaw::Extension { extension_id } => Self::Extension { extension_id },
        };
        spec.validate()?;
        Ok(spec)
    }
}

impl WeightingModelSpec {
    /// Check the spec's invariants.
    ///
    /// # Errors
    /// `CoreError::Validation` on zero `top_n`/lookback or bad weights.
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::EqualWeightLotPool
            | Self::IndexConstituentWeight { .. }
            | Self::Extension { .. } => Ok(()),
            Self::FactorRankTopN {
                top_n,
                lookback_sessions,
                ..
            } => {
                if *top_n == 0 || *lookback_sessions == 0 {
                    return verr("top_n and lookback_sessions must be >= 1");
                }
                Ok(())
            }
            Self::TargetWeights { weights } => {
                if weights.is_empty() {
                    return verr("target weights must be non-empty");
                }
                let mut sum = Decimal::ZERO;
                for (i, w) in weights.iter().enumerate() {
                    w.validate()?;
                    if weights[i + 1..]
                        .iter()
                        .any(|o| o.instrument == w.instrument)
                    {
                        return verr("duplicate instrument in target weights");
                    }
                    sum = match sum.checked_add(w.weight_pct) {
                        Some(total) => total,
                        None => return verr("target weights overflow"),
                    };
                }
                if sum != Decimal::from(100) {
                    return verr("target weights must sum to exactly 100");
                }
                Ok(())
            }
        }
    }
}
