//! Recurring cash-flow (SIP) schedule contract.
//!
//! Pure and clock-free: all dates are IST calendar dates, and the exchange
//! calendar is injected through [`TradingCalendar`]. Cites tantra-core
//! gap 0012 / plan 0007.

use chrono::{Datelike, Days, Months, NaiveDate};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::calendar::TradingCalendar;
use crate::error::CoreError;
use crate::types::Money;

/// Maximum number of periodic installments in one schedule.
pub const MAX_INSTALLMENTS: u16 = 600;
/// Maximum days a scheduled date may be rolled forward to find a trading day.
pub const MAX_ROLL_FORWARD_DAYS: u32 = 31;

/// How often a periodic contribution is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    rename_all = "snake_case",
    deny_unknown_fields,
    try_from = "ContributionCadenceRaw"
)]
pub enum ContributionCadence {
    /// Every 7 days from the start date.
    Weekly,
    /// Every 14 days from the start date.
    BiWeekly,
    /// A fixed IST day of month (`1..=28`).
    MonthlyIstDay {
        /// Day of month, `1..=28`.
        day: u8,
    },
    /// Every 3 months from the start date (month-end clamped).
    Quarterly,
}

/// Unvalidated wire mirror of [`ContributionCadence`], so a standalone
/// deserialize enforces the `1..=28` day bound too.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ContributionCadenceRaw {
    Weekly,
    BiWeekly,
    MonthlyIstDay { day: u8 },
    Quarterly,
}

impl TryFrom<ContributionCadenceRaw> for ContributionCadence {
    type Error = CoreError;

    fn try_from(raw: ContributionCadenceRaw) -> Result<Self, Self::Error> {
        let cadence = match raw {
            ContributionCadenceRaw::Weekly => Self::Weekly,
            ContributionCadenceRaw::BiWeekly => Self::BiWeekly,
            ContributionCadenceRaw::MonthlyIstDay { day } => Self::MonthlyIstDay { day },
            ContributionCadenceRaw::Quarterly => Self::Quarterly,
        };
        cadence.validate()?;
        Ok(cadence)
    }
}

impl ContributionCadence {
    /// Validates cadence parameters.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if a monthly day is outside `1..=28`.
    pub fn validate(&self) -> Result<(), CoreError> {
        if let Self::MonthlyIstDay { day } = self
            && !(1..=28).contains(day)
        {
            return Err(CoreError::Validation(format!(
                "monthly contribution day must be in 1..=28, got {day}"
            )));
        }
        Ok(())
    }
}

/// Kind of a materialized cash flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum CashFlowKind {
    /// The initial lump sum.
    Initial,
    /// A periodic installment.
    Periodic,
}

/// One materialized cash flow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct CashFlowEvent {
    /// IST date of the flow (rolled to a trading day).
    pub date_ist: NaiveDate,
    /// Amount contributed.
    pub amount: Money,
    /// Initial or periodic.
    pub kind: CashFlowKind,
    /// 0 for the initial flow, `1..=N` for periodic installments.
    pub installment: u16,
}

/// Unvalidated input for [`CashFlowSchedule`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CashFlowScheduleParts {
    /// Initial lump sum (may be zero).
    pub initial_capital: Money,
    /// Amount per periodic installment (positive).
    pub periodic_amount: Money,
    /// Installment cadence.
    pub cadence: ContributionCadence,
    /// Number of periodic installments.
    pub installments: u16,
    /// First IST date of the schedule.
    pub start_date_ist: NaiveDate,
}

/// Validated recurring contribution schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "CashFlowScheduleParts", deny_unknown_fields)]
pub struct CashFlowSchedule {
    initial_capital: Money,
    periodic_amount: Money,
    cadence: ContributionCadence,
    installments: u16,
    start_date_ist: NaiveDate,
}

impl TryFrom<CashFlowScheduleParts> for CashFlowSchedule {
    type Error = CoreError;
    fn try_from(parts: CashFlowScheduleParts) -> Result<Self, Self::Error> {
        Self::try_new(parts)
    }
}

fn overflow(what: &str) -> CoreError {
    CoreError::Validation(format!("cash-flow {what} overflow"))
}

impl CashFlowSchedule {
    /// Validates and builds a schedule.
    ///
    /// # Errors
    /// [`CoreError::Validation`] / [`CoreError::CurrencyMismatch`] on any
    /// invariant violation.
    pub fn try_new(parts: CashFlowScheduleParts) -> Result<Self, CoreError> {
        if parts.installments == 0 || parts.installments > MAX_INSTALLMENTS {
            return Err(CoreError::Validation(format!(
                "installments must be in 1..={MAX_INSTALLMENTS}, got {}",
                parts.installments
            )));
        }
        if parts.periodic_amount.currency() != parts.initial_capital.currency() {
            return Err(CoreError::CurrencyMismatch {
                left: parts.initial_capital.currency(),
                right: parts.periodic_amount.currency(),
            });
        }
        if parts.periodic_amount.amount() <= Decimal::ZERO {
            return Err(CoreError::Validation(
                "periodic_amount must be positive".into(),
            ));
        }
        if parts.initial_capital.amount() < Decimal::ZERO {
            return Err(CoreError::Validation(
                "initial_capital must be non-negative".into(),
            ));
        }
        parts.cadence.validate()?;
        Ok(Self {
            initial_capital: parts.initial_capital,
            periodic_amount: parts.periodic_amount,
            cadence: parts.cadence,
            installments: parts.installments,
            start_date_ist: parts.start_date_ist,
        })
    }

    /// Initial lump sum.
    pub fn initial_capital(&self) -> Money {
        self.initial_capital
    }
    /// Periodic installment amount.
    pub fn periodic_amount(&self) -> Money {
        self.periodic_amount
    }
    /// Cadence.
    pub fn cadence(&self) -> ContributionCadence {
        self.cadence
    }
    /// Number of periodic installments.
    pub fn installments(&self) -> u16 {
        self.installments
    }
    /// Start date (IST).
    pub fn start_date_ist(&self) -> NaiveDate {
        self.start_date_ist
    }

    /// Raw (un-rolled) periodic dates, exactly `installments` entries.
    ///
    /// # Errors
    /// [`CoreError::Validation`] on date overflow.
    pub fn scheduled_dates(&self) -> Result<Vec<NaiveDate>, CoreError> {
        let start = self.start_date_ist;
        let n = u32::from(self.installments);
        let mut out = Vec::with_capacity(usize::from(self.installments));
        match self.cadence {
            ContributionCadence::Weekly | ContributionCadence::BiWeekly => {
                let step: u64 = if matches!(self.cadence, ContributionCadence::Weekly) {
                    7
                } else {
                    14
                };
                for k in 0..u64::from(n) {
                    let d = start
                        .checked_add_days(Days::new(step * k))
                        .ok_or_else(|| overflow("date"))?;
                    out.push(d);
                }
            }
            ContributionCadence::Quarterly => {
                for k in 0..n {
                    let d = start
                        .checked_add_months(Months::new(3 * k))
                        .ok_or_else(|| overflow("date"))?;
                    out.push(d);
                }
            }
            ContributionCadence::MonthlyIstDay { day } => {
                let day = u32::from(day);
                let first = if start.day() <= day {
                    NaiveDate::from_ymd_opt(start.year(), start.month(), day)
                } else {
                    start
                        .with_day(1)
                        .and_then(|d| d.checked_add_months(Months::new(1)))
                        .and_then(|d| d.with_day(day))
                }
                .ok_or_else(|| overflow("date"))?;
                for k in 0..n {
                    let d = first
                        .checked_add_months(Months::new(k))
                        .ok_or_else(|| overflow("date"))?;
                    out.push(d);
                }
            }
        }
        Ok(out)
    }

    /// Scheduled dates rolled forward to trading days.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if no trading day is found within
    /// [`MAX_ROLL_FORWARD_DAYS`] days of a scheduled date.
    pub fn expand_dates(
        &self,
        calendar: &dyn TradingCalendar,
    ) -> Result<Vec<NaiveDate>, CoreError> {
        self.scheduled_dates()?
            .into_iter()
            .map(|d| roll_forward(d, calendar))
            .collect()
    }

    /// Materializes the schedule into dated cash-flow events.
    ///
    /// # Errors
    /// See [`Self::expand_dates`].
    pub fn expand(&self, calendar: &dyn TradingCalendar) -> Result<Vec<CashFlowEvent>, CoreError> {
        let dates = self.expand_dates(calendar)?;
        let mut out = Vec::with_capacity(dates.len() + 1);
        if self.initial_capital.amount() > Decimal::ZERO {
            out.push(CashFlowEvent {
                date_ist: roll_forward(self.start_date_ist, calendar)?,
                amount: self.initial_capital,
                kind: CashFlowKind::Initial,
                installment: 0,
            });
        }
        for (i, date_ist) in dates.into_iter().enumerate() {
            let installment = u16::try_from(i + 1).map_err(|_| overflow("installment"))?;
            out.push(CashFlowEvent {
                date_ist,
                amount: self.periodic_amount,
                kind: CashFlowKind::Periodic,
                installment,
            });
        }
        Ok(out)
    }

    /// `initial + periodic * installments`.
    ///
    /// # Errors
    /// [`CoreError::Validation`] on arithmetic overflow.
    pub fn total_contributed(&self) -> Result<Money, CoreError> {
        let periodic = self
            .periodic_amount
            .amount()
            .checked_mul(Decimal::from(self.installments))
            .ok_or_else(|| overflow("total"))?;
        let total = self
            .initial_capital
            .amount()
            .checked_add(periodic)
            .ok_or_else(|| overflow("total"))?;
        Ok(Money::new(total, self.initial_capital.currency()))
    }
}

fn roll_forward(date: NaiveDate, calendar: &dyn TradingCalendar) -> Result<NaiveDate, CoreError> {
    let mut d = date;
    for _ in 0..=MAX_ROLL_FORWARD_DAYS {
        if calendar.is_trading_day(d) {
            return Ok(d);
        }
        d = d.succ_opt().ok_or_else(|| overflow("date"))?;
    }
    Err(CoreError::Validation(format!(
        "no trading day within {MAX_ROLL_FORWARD_DAYS} days of {date}"
    )))
}
