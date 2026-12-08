//! Verifiable research dossier contract (closed schema, pure, zero I/O).
//!
//! Every dossier an AI agent produces is untrusted input: construction fails
//! closed when provenance, portfolio-impact, or suitability evidence required
//! by the use case is missing or inconsistent. Cites tantra-core gap 0011 /
//! plan 0007.

use std::fmt;

use chrono::{DateTime, FixedOffset, NaiveDate};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::trade_plan::TradePlan;
use tantra_core::analytics::ValidationBlock;
use tantra_core::cashflow::CashFlowSchedule;
use tantra_core::classification::Sector;
use tantra_core::error::CoreError;
use tantra_core::options_suitability::OptionsCapitalCheck;
use tantra_core::order::FeeBreakdown;
use tantra_core::types::{InstrumentId, Money, Price};

/// IST offset in seconds (+05:30).
const IST_OFFSET_SECS: i32 = 19_800;

fn invalid(msg: impl Into<String>) -> CoreError {
    CoreError::Validation(msg.into())
}

fn in_unit(name: &str, v: Decimal) -> Result<(), CoreError> {
    if v < Decimal::ZERO || v > Decimal::ONE {
        return Err(invalid(format!("{name} must be in [0, 1]")));
    }
    Ok(())
}

fn is_lower_hex(s: &str) -> bool {
    s.bytes()
        .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Identifier of a research dossier (caller-injected; never generated here).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(transparent)]
pub struct DossierId(pub Uuid);

impl DossierId {
    /// Wraps a UUID.
    pub fn new(id: Uuid) -> Self {
        Self(id)
    }
    /// Underlying UUID.
    pub fn as_uuid(&self) -> Uuid {
        self.0
    }
}

impl fmt::Display for DossierId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// The research use case a dossier answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum UseCaseKind {
    /// Deploying a lump sum of capital.
    CapitalDeployment,
    /// Options trade suitability for a given capital.
    OptionsSuitability,
    /// Recurring savings (SIP) plan.
    RecurringSavingsPlan,
    /// Free-form research.
    CustomResearch,
}

/// Verification outcome of a dossier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStatus {
    /// Fully verified against backtests/data.
    Verified,
    /// Some capabilities were unavailable.
    PartialUnavailable,
    /// Could not be verified; no candidates may be actionable.
    UnverifiedRejected,
}

/// Unvalidated input for [`VerificationReceipt`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VerificationReceiptParts {
    /// Receipt identifier.
    pub receipt_id: Uuid,
    /// Lakehouse commit the data was read at.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lakehouse_commit_sha: Option<String>,
    /// As-of timestamp (must carry the +05:30 IST offset).
    pub as_of_ist: DateTime<FixedOffset>,
    /// Backtest run ids supporting the dossier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub backtest_run_ids: Vec<String>,
    /// Data reference ids supporting the dossier.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub data_ref_ids: Vec<String>,
    /// SHA-256 hashes (64 lowercase hex) of audited decisions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub decision_audit_hashes: Vec<String>,
    /// Fee schedule used (see `FeeSchedulePort::schedule_id`).
    pub fee_schedule_id: String,
    /// Statistical validation gates, if run.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation_block: Option<ValidationBlock>,
    /// Capabilities that were unavailable during verification.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable_capabilities: Vec<String>,
    /// Verification status.
    pub status: VerificationStatus,
}

/// Provenance receipt proving what a dossier was verified against.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "VerificationReceiptParts", deny_unknown_fields)]
pub struct VerificationReceipt {
    receipt_id: Uuid,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    lakehouse_commit_sha: Option<String>,
    as_of_ist: DateTime<FixedOffset>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    backtest_run_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    data_ref_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    decision_audit_hashes: Vec<String>,
    fee_schedule_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    validation_block: Option<ValidationBlock>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    unavailable_capabilities: Vec<String>,
    status: VerificationStatus,
}

impl TryFrom<VerificationReceiptParts> for VerificationReceipt {
    type Error = CoreError;
    fn try_from(p: VerificationReceiptParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl VerificationReceipt {
    /// Validates and builds a receipt.
    ///
    /// # Errors
    /// [`CoreError::Validation`] on any invariant violation.
    pub fn try_new(p: VerificationReceiptParts) -> Result<Self, CoreError> {
        if p.as_of_ist.offset().local_minus_utc() != IST_OFFSET_SECS {
            return Err(invalid("as_of_ist must carry the +05:30 offset"));
        }
        if let Some(sha) = &p.lakehouse_commit_sha
            && !((7..=64).contains(&sha.len()) && is_lower_hex(sha))
        {
            return Err(invalid("lakehouse_commit_sha must be 7..=64 lowercase hex"));
        }
        for h in &p.decision_audit_hashes {
            if h.len() != 64 || !is_lower_hex(h) {
                return Err(invalid(
                    "decision_audit_hashes entries must be 64 lowercase hex (SHA-256)",
                ));
            }
        }
        for (name, ids) in [
            ("backtest_run_ids", &p.backtest_run_ids),
            ("data_ref_ids", &p.data_ref_ids),
            ("unavailable_capabilities", &p.unavailable_capabilities),
        ] {
            if ids.iter().any(|s| s.trim().is_empty()) {
                return Err(invalid(format!("{name} entries must be non-empty")));
            }
        }
        match p.status {
            VerificationStatus::Verified => {
                if p.fee_schedule_id.trim().is_empty() {
                    return Err(invalid("verified receipt requires fee_schedule_id"));
                }
                if p.backtest_run_ids.is_empty() && p.data_ref_ids.is_empty() {
                    return Err(invalid(
                        "verified receipt requires backtest_run_ids or data_ref_ids",
                    ));
                }
                if !p.unavailable_capabilities.is_empty() {
                    return Err(invalid(
                        "verified receipt must not list unavailable capabilities",
                    ));
                }
                if p.validation_block.as_ref().is_some_and(|v| !v.passed) {
                    return Err(invalid("verified receipt has a failing validation_block"));
                }
            }
            VerificationStatus::PartialUnavailable => {
                if p.unavailable_capabilities.is_empty() {
                    return Err(invalid(
                        "partial_unavailable receipt requires unavailable_capabilities",
                    ));
                }
            }
            VerificationStatus::UnverifiedRejected => {}
        }
        Ok(Self {
            receipt_id: p.receipt_id,
            lakehouse_commit_sha: p.lakehouse_commit_sha,
            as_of_ist: p.as_of_ist,
            backtest_run_ids: p.backtest_run_ids,
            data_ref_ids: p.data_ref_ids,
            decision_audit_hashes: p.decision_audit_hashes,
            fee_schedule_id: p.fee_schedule_id,
            validation_block: p.validation_block,
            unavailable_capabilities: p.unavailable_capabilities,
            status: p.status,
        })
    }

    /// Receipt id.
    pub fn receipt_id(&self) -> Uuid {
        self.receipt_id
    }
    /// Lakehouse commit sha.
    pub fn lakehouse_commit_sha(&self) -> Option<&str> {
        self.lakehouse_commit_sha.as_deref()
    }
    /// As-of timestamp (IST).
    pub fn as_of_ist(&self) -> DateTime<FixedOffset> {
        self.as_of_ist
    }
    /// Backtest run ids.
    pub fn backtest_run_ids(&self) -> &[String] {
        &self.backtest_run_ids
    }
    /// Data reference ids.
    pub fn data_ref_ids(&self) -> &[String] {
        &self.data_ref_ids
    }
    /// Decision audit hashes.
    pub fn decision_audit_hashes(&self) -> &[String] {
        &self.decision_audit_hashes
    }
    /// Fee schedule id.
    pub fn fee_schedule_id(&self) -> &str {
        &self.fee_schedule_id
    }
    /// Validation block.
    pub fn validation_block(&self) -> Option<&ValidationBlock> {
        self.validation_block.as_ref()
    }
    /// Unavailable capabilities.
    pub fn unavailable_capabilities(&self) -> &[String] {
        &self.unavailable_capabilities
    }
    /// Status.
    pub fn status(&self) -> VerificationStatus {
        self.status
    }
}

/// Weight of one sector in a portfolio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SectorWeight {
    /// Sector.
    pub sector: Sector,
    /// Weight in `[0, 1]`.
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    pub weight: Decimal,
}

/// Weight of one instrument in a portfolio (gap 0013).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct InstrumentWeight {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Weight in `[0, 1]`.
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    pub weight: Decimal,
}

/// Correlation of a candidate instrument with the existing portfolio.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarginalCorrelation {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Correlation in `[-1, 1]`.
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    pub correlation: Decimal,
}

/// Kind of single-point accumulation risk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum AccumulationKind {
    /// One name exceeds its limit.
    SingleName,
    /// One sector exceeds its limit.
    Sector,
    /// A correlation cluster exceeds its limit.
    CorrelationCluster,
    /// One underlying (across derivatives) exceeds its limit.
    Underlying,
}

/// A breached concentration limit after the proposed change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct AccumulationFlag {
    /// Kind of accumulation.
    pub kind: AccumulationKind,
    /// Subject (symbol, sector, or cluster label).
    pub subject: String,
    /// Weight after the proposed change.
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    pub weight_after: Decimal,
    /// Configured limit.
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    pub limit: Decimal,
}

/// Unvalidated input for [`PortfolioImpactDelta`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PortfolioImpactDeltaParts {
    /// Total equity before.
    pub total_equity_before: Money,
    /// Total equity after.
    pub total_equity_after: Money,
    /// Herfindahl-Hirschman index before.
    #[serde(with = "tantra_core::decimal_wire")]
    pub hhi_before: Decimal,
    /// HHI after.
    #[serde(with = "tantra_core::decimal_wire")]
    pub hhi_after: Decimal,
    /// Effective number of positions before.
    #[serde(with = "tantra_core::decimal_wire")]
    pub effective_n_before: Decimal,
    /// Effective number of positions after.
    #[serde(with = "tantra_core::decimal_wire")]
    pub effective_n_after: Decimal,
    /// Largest single weight before.
    #[serde(with = "tantra_core::decimal_wire")]
    pub max_single_weight_before: Decimal,
    /// Largest single weight after.
    #[serde(with = "tantra_core::decimal_wire")]
    pub max_single_weight_after: Decimal,
    /// Sector weights before.
    #[serde(default)]
    pub sector_weights_before: Vec<SectorWeight>,
    /// Sector weights after.
    #[serde(default)]
    pub sector_weights_after: Vec<SectorWeight>,
    /// Per-instrument weights before (display; gap 0013).
    #[serde(default)]
    pub instrument_weights_before: Vec<InstrumentWeight>,
    /// Per-instrument weights after (display; gap 0013).
    #[serde(default)]
    pub instrument_weights_after: Vec<InstrumentWeight>,
    /// Marginal correlations of candidates.
    #[serde(default)]
    pub marginal_correlations: Vec<MarginalCorrelation>,
    /// Breached accumulation limits.
    #[serde(default)]
    pub single_point_accumulation_flags: Vec<AccumulationFlag>,
}

/// Before/after portfolio concentration impact of a proposed change.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "PortfolioImpactDeltaParts", deny_unknown_fields)]
pub struct PortfolioImpactDelta {
    total_equity_before: Money,
    total_equity_after: Money,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    hhi_before: Decimal,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    hhi_after: Decimal,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    effective_n_before: Decimal,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    effective_n_after: Decimal,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    max_single_weight_before: Decimal,
    #[serde(with = "tantra_core::decimal_wire")]
    #[schemars(with = "String")]
    max_single_weight_after: Decimal,
    #[serde(default)]
    sector_weights_before: Vec<SectorWeight>,
    #[serde(default)]
    sector_weights_after: Vec<SectorWeight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    instrument_weights_before: Vec<InstrumentWeight>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    instrument_weights_after: Vec<InstrumentWeight>,
    #[serde(default)]
    marginal_correlations: Vec<MarginalCorrelation>,
    #[serde(default)]
    single_point_accumulation_flags: Vec<AccumulationFlag>,
}

impl TryFrom<PortfolioImpactDeltaParts> for PortfolioImpactDelta {
    type Error = CoreError;
    fn try_from(p: PortfolioImpactDeltaParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

fn check_sectors(name: &str, list: &[SectorWeight]) -> Result<(), CoreError> {
    for (i, sw) in list.iter().enumerate() {
        in_unit(name, sw.weight)?;
        if list[..i].iter().any(|o| o.sector == sw.sector) {
            return Err(invalid(format!("{name} contains a duplicate sector")));
        }
    }
    Ok(())
}

fn check_instrument_weights(name: &str, list: &[InstrumentWeight]) -> Result<(), CoreError> {
    for (i, iw) in list.iter().enumerate() {
        in_unit(name, iw.weight)?;
        if list[..i].iter().any(|o| o.instrument == iw.instrument) {
            return Err(invalid(format!("{name} contains a duplicate instrument")));
        }
    }
    Ok(())
}

impl PortfolioImpactDelta {
    /// Validates and builds the delta.
    ///
    /// # Errors
    /// [`CoreError::Validation`] / [`CoreError::CurrencyMismatch`] on any
    /// invariant violation.
    pub fn try_new(p: PortfolioImpactDeltaParts) -> Result<Self, CoreError> {
        if p.total_equity_before.currency() != p.total_equity_after.currency() {
            return Err(CoreError::CurrencyMismatch {
                left: p.total_equity_before.currency(),
                right: p.total_equity_after.currency(),
            });
        }
        if p.total_equity_before.amount() < Decimal::ZERO
            || p.total_equity_after.amount() < Decimal::ZERO
        {
            return Err(invalid("total equity must be >= 0"));
        }
        in_unit("hhi_before", p.hhi_before)?;
        in_unit("hhi_after", p.hhi_after)?;
        in_unit("max_single_weight_before", p.max_single_weight_before)?;
        in_unit("max_single_weight_after", p.max_single_weight_after)?;
        if p.effective_n_before < Decimal::ZERO || p.effective_n_after < Decimal::ZERO {
            return Err(invalid("effective_n must be >= 0"));
        }
        check_sectors("sector_weights_before", &p.sector_weights_before)?;
        check_sectors("sector_weights_after", &p.sector_weights_after)?;
        check_instrument_weights("instrument_weights_before", &p.instrument_weights_before)?;
        check_instrument_weights("instrument_weights_after", &p.instrument_weights_after)?;
        for c in &p.marginal_correlations {
            if c.correlation < -Decimal::ONE || c.correlation > Decimal::ONE {
                return Err(invalid("correlation must be in [-1, 1]"));
            }
        }
        for f in &p.single_point_accumulation_flags {
            in_unit("accumulation weight_after", f.weight_after)?;
            in_unit("accumulation limit", f.limit)?;
            if f.weight_after <= f.limit {
                return Err(invalid("accumulation flag requires weight_after > limit"));
            }
        }
        Ok(Self {
            total_equity_before: p.total_equity_before,
            total_equity_after: p.total_equity_after,
            hhi_before: p.hhi_before,
            hhi_after: p.hhi_after,
            effective_n_before: p.effective_n_before,
            effective_n_after: p.effective_n_after,
            max_single_weight_before: p.max_single_weight_before,
            max_single_weight_after: p.max_single_weight_after,
            sector_weights_before: p.sector_weights_before,
            sector_weights_after: p.sector_weights_after,
            instrument_weights_before: p.instrument_weights_before,
            instrument_weights_after: p.instrument_weights_after,
            marginal_correlations: p.marginal_correlations,
            single_point_accumulation_flags: p.single_point_accumulation_flags,
        })
    }

    /// Total equity before.
    pub fn total_equity_before(&self) -> Money {
        self.total_equity_before
    }
    /// Total equity after.
    pub fn total_equity_after(&self) -> Money {
        self.total_equity_after
    }
    /// HHI before.
    pub fn hhi_before(&self) -> Decimal {
        self.hhi_before
    }
    /// HHI after.
    pub fn hhi_after(&self) -> Decimal {
        self.hhi_after
    }
    /// Effective N before.
    pub fn effective_n_before(&self) -> Decimal {
        self.effective_n_before
    }
    /// Effective N after.
    pub fn effective_n_after(&self) -> Decimal {
        self.effective_n_after
    }
    /// Max single weight before.
    pub fn max_single_weight_before(&self) -> Decimal {
        self.max_single_weight_before
    }
    /// Max single weight after.
    pub fn max_single_weight_after(&self) -> Decimal {
        self.max_single_weight_after
    }
    /// Sector weights before.
    pub fn sector_weights_before(&self) -> &[SectorWeight] {
        &self.sector_weights_before
    }
    /// Sector weights after.
    pub fn sector_weights_after(&self) -> &[SectorWeight] {
        &self.sector_weights_after
    }
    /// Per-instrument weights before.
    pub fn instrument_weights_before(&self) -> &[InstrumentWeight] {
        &self.instrument_weights_before
    }
    /// Per-instrument weights after.
    pub fn instrument_weights_after(&self) -> &[InstrumentWeight] {
        &self.instrument_weights_after
    }
    /// Marginal correlations.
    pub fn marginal_correlations(&self) -> &[MarginalCorrelation] {
        &self.marginal_correlations
    }
    /// Accumulation flags.
    pub fn single_point_accumulation_flags(&self) -> &[AccumulationFlag] {
        &self.single_point_accumulation_flags
    }
    /// True when the change increases concentration (HHI rises).
    pub fn is_concentrating(&self) -> bool {
        self.hhi_after > self.hhi_before
    }
}

/// One point of a payoff curve.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PayoffPoint {
    /// Underlying price at expiry.
    pub underlying_price: Price,
    /// Profit or loss at that price.
    pub pnl: Money,
}

/// Unvalidated input for [`PayoffCurveSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PayoffCurveSpecParts {
    /// Curve points (strictly ascending in price, at least two).
    pub points: Vec<PayoffPoint>,
    /// Breakeven prices (strictly ascending).
    #[serde(default)]
    pub breakevens: Vec<Price>,
    /// Maximum profit magnitude; `None` means unbounded.
    #[serde(default)]
    pub max_profit: Option<Money>,
    /// Maximum loss magnitude (non-negative); `None` means unbounded.
    #[serde(default)]
    pub max_loss: Option<Money>,
}

/// Payoff curve of a candidate position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "PayoffCurveSpecParts", deny_unknown_fields)]
pub struct PayoffCurveSpec {
    points: Vec<PayoffPoint>,
    #[serde(default)]
    breakevens: Vec<Price>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_profit: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_loss: Option<Money>,
}

impl TryFrom<PayoffCurveSpecParts> for PayoffCurveSpec {
    type Error = CoreError;
    fn try_from(p: PayoffCurveSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl PayoffCurveSpec {
    /// Validates and builds the curve.
    ///
    /// # Errors
    /// [`CoreError::Validation`] / [`CoreError::CurrencyMismatch`] on any
    /// invariant violation.
    pub fn try_new(p: PayoffCurveSpecParts) -> Result<Self, CoreError> {
        if p.points.len() < 2 {
            return Err(invalid("payoff curve requires at least 2 points"));
        }
        if p.points
            .windows(2)
            .any(|w| w[0].underlying_price.value() >= w[1].underlying_price.value())
        {
            return Err(invalid("payoff points must be strictly ascending in price"));
        }
        let cur = p.points[0].pnl.currency();
        let mut currencies = p
            .points
            .iter()
            .map(|pt| pt.pnl.currency())
            .collect::<Vec<_>>();
        currencies.extend(p.max_profit.iter().map(Money::currency));
        currencies.extend(p.max_loss.iter().map(Money::currency));
        if let Some(other) = currencies.into_iter().find(|c| *c != cur) {
            return Err(CoreError::CurrencyMismatch {
                left: cur,
                right: other,
            });
        }
        if p.max_profit.is_some_and(|m| m.amount() < Decimal::ZERO)
            || p.max_loss.is_some_and(|m| m.amount() < Decimal::ZERO)
        {
            return Err(invalid(
                "max_profit and max_loss must be non-negative magnitudes",
            ));
        }
        if p.breakevens
            .windows(2)
            .any(|w| w[0].value() >= w[1].value())
        {
            return Err(invalid("breakevens must be strictly ascending"));
        }
        Ok(Self {
            points: p.points,
            breakevens: p.breakevens,
            max_profit: p.max_profit,
            max_loss: p.max_loss,
        })
    }

    /// Curve points.
    pub fn points(&self) -> &[PayoffPoint] {
        &self.points
    }
    /// Breakeven prices.
    pub fn breakevens(&self) -> &[Price] {
        &self.breakevens
    }
    /// Maximum profit (`None` = unbounded).
    pub fn max_profit(&self) -> Option<Money> {
        self.max_profit
    }
    /// Maximum loss magnitude (`None` = unbounded).
    pub fn max_loss(&self) -> Option<Money> {
        self.max_loss
    }
}

/// One period of a projected cash-flow path (gap 0013).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ProjectionPoint {
    /// Period date (IST calendar date).
    pub date_ist: NaiveDate,
    /// Cumulative contributed amount at this date.
    pub contributed: Money,
    /// Bootstrap 10th-percentile portfolio value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_p10: Option<Money>,
    /// Bootstrap median portfolio value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_p50: Option<Money>,
    /// Bootstrap 90th-percentile portfolio value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value_p90: Option<Money>,
    /// Carry-forward residual cash (unallocated remainder).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual_cash: Option<Money>,
    /// Sleeve (instrument) weights at this period.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sleeve_weights: Vec<InstrumentWeight>,
}

fn check_point(cur: tantra_core::types::Currency, pt: &ProjectionPoint) -> Result<(), CoreError> {
    for m in std::iter::once(pt.contributed)
        .chain(pt.value_p10)
        .chain(pt.value_p50)
        .chain(pt.value_p90)
        .chain(pt.residual_cash)
    {
        if m.currency() != cur {
            return Err(CoreError::CurrencyMismatch {
                left: cur,
                right: m.currency(),
            });
        }
    }
    if pt.contributed.amount() < Decimal::ZERO
        || pt.residual_cash.is_some_and(|m| m.amount() < Decimal::ZERO)
    {
        return Err(invalid(
            "projection contributed and residual_cash must be >= 0",
        ));
    }
    let q = [pt.value_p10, pt.value_p50, pt.value_p90];
    let present: Vec<Decimal> = q.iter().flatten().map(|m| m.amount()).collect();
    if present.windows(2).any(|w| w[0] > w[1]) {
        return Err(invalid(
            "projection percentiles must satisfy p10 <= p50 <= p90",
        ));
    }
    check_instrument_weights("sleeve_weights", &pt.sleeve_weights)
}

/// Unvalidated input for [`CashFlowProjectionSummary`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashFlowProjectionSummaryParts {
    /// Schedule projected.
    pub schedule: CashFlowSchedule,
    /// Total contributed (must equal the schedule's total).
    pub total_contributed: Money,
    /// Projected terminal value, if computed.
    #[serde(default)]
    pub projected_terminal_value: Option<Money>,
    /// Annualized internal rate of return, if computed.
    #[serde(default)]
    #[serde(with = "tantra_core::decimal_wire::option")]
    pub xirr: Option<Decimal>,
    /// Maximum drawdown percent in `[0, 100]`, if computed.
    #[serde(default)]
    #[serde(with = "tantra_core::decimal_wire::option")]
    pub max_drawdown_pct: Option<Decimal>,
    /// Per-period projection path (strictly ascending dates; gap 0013).
    #[serde(default)]
    pub path: Vec<ProjectionPoint>,
    /// Time-weighted rate of return, if computed.
    #[serde(default)]
    #[serde(with = "tantra_core::decimal_wire::option")]
    pub twrr: Option<Decimal>,
    /// Benchmark XIRR over the same cash flows, if computed.
    #[serde(default)]
    #[serde(with = "tantra_core::decimal_wire::option")]
    pub benchmark_xirr: Option<Decimal>,
}

/// Summary of a projected recurring-contribution plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "CashFlowProjectionSummaryParts", deny_unknown_fields)]
pub struct CashFlowProjectionSummary {
    schedule: CashFlowSchedule,
    total_contributed: Money,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    projected_terminal_value: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    xirr: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    max_drawdown_pct: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    path: Vec<ProjectionPoint>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    twrr: Option<Decimal>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    benchmark_xirr: Option<Decimal>,
}

impl TryFrom<CashFlowProjectionSummaryParts> for CashFlowProjectionSummary {
    type Error = CoreError;
    fn try_from(p: CashFlowProjectionSummaryParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl CashFlowProjectionSummary {
    /// Validates and builds the summary.
    ///
    /// # Errors
    /// [`CoreError::Validation`] / [`CoreError::CurrencyMismatch`] on any
    /// invariant violation.
    pub fn try_new(p: CashFlowProjectionSummaryParts) -> Result<Self, CoreError> {
        let expected = p.schedule.total_contributed()?;
        if p.total_contributed.currency() != expected.currency() {
            return Err(CoreError::CurrencyMismatch {
                left: expected.currency(),
                right: p.total_contributed.currency(),
            });
        }
        if p.total_contributed.amount() != expected.amount() {
            return Err(invalid("total_contributed does not match the schedule"));
        }
        if let Some(tv) = p.projected_terminal_value
            && tv.currency() != expected.currency()
        {
            return Err(CoreError::CurrencyMismatch {
                left: expected.currency(),
                right: tv.currency(),
            });
        }
        if p.max_drawdown_pct
            .is_some_and(|d| d < Decimal::ZERO || d > Decimal::ONE_HUNDRED)
        {
            return Err(invalid("max_drawdown_pct must be in [0, 100]"));
        }
        for pt in &p.path {
            check_point(expected.currency(), pt)?;
        }
        if p.path.windows(2).any(|w| w[0].date_ist >= w[1].date_ist) {
            return Err(invalid("projection path dates must be strictly ascending"));
        }
        Ok(Self {
            schedule: p.schedule,
            total_contributed: p.total_contributed,
            projected_terminal_value: p.projected_terminal_value,
            xirr: p.xirr,
            max_drawdown_pct: p.max_drawdown_pct,
            path: p.path,
            twrr: p.twrr,
            benchmark_xirr: p.benchmark_xirr,
        })
    }

    /// Schedule.
    pub fn schedule(&self) -> &CashFlowSchedule {
        &self.schedule
    }
    /// Total contributed.
    pub fn total_contributed(&self) -> Money {
        self.total_contributed
    }
    /// Projected terminal value.
    pub fn projected_terminal_value(&self) -> Option<Money> {
        self.projected_terminal_value
    }
    /// XIRR.
    pub fn xirr(&self) -> Option<Decimal> {
        self.xirr
    }
    /// Max drawdown percent.
    pub fn max_drawdown_pct(&self) -> Option<Decimal> {
        self.max_drawdown_pct
    }
    /// Per-period projection path.
    pub fn path(&self) -> &[ProjectionPoint] {
        &self.path
    }
    /// Time-weighted rate of return.
    pub fn twrr(&self) -> Option<Decimal> {
        self.twrr
    }
    /// Benchmark XIRR.
    pub fn benchmark_xirr(&self) -> Option<Decimal> {
        self.benchmark_xirr
    }
}

/// A candidate trade proposed by a dossier.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CandidateTradeSpec {
    /// The trade plan.
    pub plan: TradePlan,
    /// Why this candidate is proposed.
    pub rationale: String,
    /// Estimated round-trip fees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_fees: Option<FeeBreakdown>,
    /// Payoff curve (derivatives).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub payoff: Option<PayoffCurveSpec>,
    /// Target portfolio weight in `[0, 1]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    pub target_weight: Option<Decimal>,
    /// Per-candidate statistical validation (gap 0013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub validation: Option<ValidationBlock>,
    /// Marginal (Euler) risk contribution (gap 0013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[serde(with = "tantra_core::decimal_wire::option")]
    #[schemars(with = "Option<String>")]
    pub marginal_risk_contribution: Option<Decimal>,
}

/// Unvalidated input for [`ResearchDossier`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResearchDossierParts {
    /// Dossier id.
    pub dossier_id: DossierId,
    /// Use case.
    pub use_case: UseCaseKind,
    /// The research question.
    pub question: String,
    /// Summary of findings.
    pub summary: String,
    /// Portfolio impact.
    #[serde(default)]
    pub portfolio_impact: Option<PortfolioImpactDelta>,
    /// Options capital check.
    #[serde(default)]
    pub options_check: Option<OptionsCapitalCheck>,
    /// Cash-flow projection.
    #[serde(default)]
    pub cash_flow: Option<CashFlowProjectionSummary>,
    /// Candidate trades.
    #[serde(default)]
    pub candidates: Vec<CandidateTradeSpec>,
    /// Verification receipt.
    pub receipt: VerificationReceipt,
}

/// Verifiable research dossier: an untrusted-AI output that fails closed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ResearchDossierParts", deny_unknown_fields)]
pub struct ResearchDossier {
    dossier_id: DossierId,
    use_case: UseCaseKind,
    question: String,
    summary: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    portfolio_impact: Option<PortfolioImpactDelta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    options_check: Option<OptionsCapitalCheck>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    cash_flow: Option<CashFlowProjectionSummary>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    candidates: Vec<CandidateTradeSpec>,
    receipt: VerificationReceipt,
}

impl TryFrom<ResearchDossierParts> for ResearchDossier {
    type Error = CoreError;
    fn try_from(p: ResearchDossierParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ResearchDossier {
    /// Validates and builds the dossier.
    ///
    /// # Errors
    /// [`CoreError::Validation`] when evidence required by the use case is
    /// missing, or candidates are present despite a refusal or an
    /// unverified receipt.
    pub fn try_new(p: ResearchDossierParts) -> Result<Self, CoreError> {
        if p.question.trim().is_empty() {
            return Err(invalid("question must be non-empty"));
        }
        match p.use_case {
            UseCaseKind::CapitalDeployment if p.portfolio_impact.is_none() => {
                return Err(invalid("capital_deployment requires portfolio_impact"));
            }
            UseCaseKind::OptionsSuitability if p.options_check.is_none() => {
                return Err(invalid("options_suitability requires options_check"));
            }
            UseCaseKind::RecurringSavingsPlan if p.cash_flow.is_none() => {
                return Err(invalid("recurring_savings_plan requires cash_flow"));
            }
            _ => {}
        }
        if p.options_check
            .as_ref()
            .is_some_and(|c| c.verdict().is_refused())
            && !p.candidates.is_empty()
        {
            return Err(invalid("refused options check forbids candidates"));
        }
        if p.receipt.status() == VerificationStatus::UnverifiedRejected && !p.candidates.is_empty()
        {
            return Err(invalid("unverified_rejected receipt forbids candidates"));
        }
        for c in &p.candidates {
            if c.rationale.trim().is_empty() {
                return Err(invalid("candidate rationale must be non-empty"));
            }
            if let Some(w) = c.target_weight {
                in_unit("candidate target_weight", w)?;
            }
        }
        Ok(Self {
            dossier_id: p.dossier_id,
            use_case: p.use_case,
            question: p.question,
            summary: p.summary,
            portfolio_impact: p.portfolio_impact,
            options_check: p.options_check,
            cash_flow: p.cash_flow,
            candidates: p.candidates,
            receipt: p.receipt,
        })
    }

    /// Dossier id.
    pub fn dossier_id(&self) -> DossierId {
        self.dossier_id
    }
    /// Use case.
    pub fn use_case(&self) -> UseCaseKind {
        self.use_case
    }
    /// Question.
    pub fn question(&self) -> &str {
        &self.question
    }
    /// Summary.
    pub fn summary(&self) -> &str {
        &self.summary
    }
    /// Portfolio impact.
    pub fn portfolio_impact(&self) -> Option<&PortfolioImpactDelta> {
        self.portfolio_impact.as_ref()
    }
    /// Options capital check.
    pub fn options_check(&self) -> Option<&OptionsCapitalCheck> {
        self.options_check.as_ref()
    }
    /// Cash-flow projection.
    pub fn cash_flow(&self) -> Option<&CashFlowProjectionSummary> {
        self.cash_flow.as_ref()
    }
    /// Candidates.
    pub fn candidates(&self) -> &[CandidateTradeSpec] {
        &self.candidates
    }
    /// Receipt.
    pub fn receipt(&self) -> &VerificationReceipt {
        &self.receipt
    }
    /// True when verified and at least one candidate exists.
    pub fn is_actionable(&self) -> bool {
        self.receipt.status() == VerificationStatus::Verified && !self.candidates.is_empty()
    }
}
