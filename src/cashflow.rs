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
    /// Every `weeks` weeks from the start date (`weeks >= 1`).
    EveryNWeeks {
        /// Week step, `>= 1`.
        weeks: u8,
    },
    /// Every `months` months on IST day `day` (`months >= 1`, `day` in `1..=28`).
    EveryNMonths {
        /// Month step, `>= 1`.
        months: u8,
        /// Day of month, `1..=28`.
        day: u8,
    },
    /// Every `days` calendar days from the start date (`days >= 1`).
    EveryNDays {
        /// Day step, `>= 1`.
        days: u16,
    },
}

/// Unvalidated wire mirror of [`ContributionCadence`], so a standalone
/// deserialize enforces the bounds too.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
enum ContributionCadenceRaw {
    Weekly,
    BiWeekly,
    MonthlyIstDay { day: u8 },
    Quarterly,
    EveryNWeeks { weeks: u8 },
    EveryNMonths { months: u8, day: u8 },
    EveryNDays { days: u16 },
}

impl TryFrom<ContributionCadenceRaw> for ContributionCadence {
    type Error = CoreError;

    fn try_from(raw: ContributionCadenceRaw) -> Result<Self, Self::Error> {
        let cadence = match raw {
            ContributionCadenceRaw::Weekly => Self::Weekly,
            ContributionCadenceRaw::BiWeekly => Self::BiWeekly,
            ContributionCadenceRaw::MonthlyIstDay { day } => Self::MonthlyIstDay { day },
            ContributionCadenceRaw::Quarterly => Self::Quarterly,
            ContributionCadenceRaw::EveryNWeeks { weeks } => Self::EveryNWeeks { weeks },
            ContributionCadenceRaw::EveryNMonths { months, day } => {
                Self::EveryNMonths { months, day }
            }
            ContributionCadenceRaw::EveryNDays { days } => Self::EveryNDays { days },
        };
        cadence.validate()?;
        Ok(cadence)
    }
}

impl ContributionCadence {
    /// Validates cadence parameters.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if a monthly day is outside `1..=28` or a
    /// step is zero.
    pub fn validate(&self) -> Result<(), CoreError> {
        let check_day = |day: u8| {
            if (1..=28).contains(&day) {
                Ok(())
            } else {
                Err(CoreError::Validation(format!(
                    "monthly contribution day must be in 1..=28, got {day}"
                )))
            }
        };
        let step = |ok: bool, what: &str| {
            if ok {
                Ok(())
            } else {
                Err(CoreError::Validation(format!("{what} step must be >= 1")))
            }
        };
        match *self {
            Self::Weekly | Self::BiWeekly | Self::Quarterly => Ok(()),
            Self::MonthlyIstDay { day } => check_day(day),
            Self::EveryNWeeks { weeks } => step(weeks >= 1, "weeks"),
            Self::EveryNMonths { months, day } => {
                step(months >= 1, "months")?;
                check_day(day)
            }
            Self::EveryNDays { days } => step(days >= 1, "days"),
        }
    }
}

/// How each periodic installment is sized.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ContributionSizing {
    /// A fixed monetary amount per installment.
    FixedAmount {
        /// Positive amount per installment.
        amount: Money,
    },
    /// `lots * basket_cost` per installment, priced by the caller at each
    /// scheduled session. `lots == 0` is a cashless rebalance.
    BasketLots {
        /// Number of whole-basket lots.
        lots: u32,
    },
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
    /// Legacy fixed amount per installment (positive); mutually exclusive
    /// with a `BasketLots` [`Self::sizing`]; one of the two is required.
    #[serde(default)]
    pub periodic_amount: Option<Money>,
    /// Explicit sizing (normally `BasketLots`).
    #[serde(default)]
    pub sizing: Option<ContributionSizing>,
    /// Installment cadence.
    pub cadence: ContributionCadence,
    /// Total schedule length (contribution/rebalance dates).
    pub installments: u16,
    /// First IST date of the schedule.
    pub start_date_ist: NaiveDate,
    /// Cap on the number of cash-injecting installments (`>= 1`).
    #[serde(default)]
    pub max_installments: Option<u32>,
    /// Last IST date (inclusive) on which cash may be injected.
    #[serde(default)]
    pub contribution_end_date: Option<NaiveDate>,
    /// Keep cashless rebalance dates after cash injection stops.
    #[serde(default)]
    pub rebalance_after_sip: bool,
}

/// Validated recurring contribution schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "CashFlowScheduleParts", deny_unknown_fields)]
pub struct CashFlowSchedule {
    initial_capital: Money,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[schemars(with = "Money")]
    periodic_amount: Option<Money>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sizing: Option<ContributionSizing>,
    cadence: ContributionCadence,
    installments: u16,
    start_date_ist: NaiveDate,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    max_installments: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    contribution_end_date: Option<NaiveDate>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    rebalance_after_sip: bool,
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
        // Normalize: explicit FixedAmount folds into the legacy field.
        let (fixed, lots) = match (parts.periodic_amount, parts.sizing) {
            (Some(_), Some(_)) => {
                return Err(CoreError::Validation(
                    "periodic_amount and sizing are mutually exclusive".into(),
                ));
            }
            (None, None) => {
                return Err(CoreError::Validation(
                    "either periodic_amount or sizing is required".into(),
                ));
            }
            (Some(a), None) | (None, Some(ContributionSizing::FixedAmount { amount: a })) => {
                (Some(a), None)
            }
            (None, Some(ContributionSizing::BasketLots { lots })) => (None, Some(lots)),
        };
        if let Some(amount) = fixed {
            if amount.currency() != parts.initial_capital.currency() {
                return Err(CoreError::CurrencyMismatch {
                    left: parts.initial_capital.currency(),
                    right: amount.currency(),
                });
            }
            if amount.amount() <= Decimal::ZERO {
                return Err(CoreError::Validation(
                    "periodic_amount must be positive".into(),
                ));
            }
        }
        if parts.initial_capital.amount() < Decimal::ZERO {
            return Err(CoreError::Validation(
                "initial_capital must be non-negative".into(),
            ));
        }
        if parts.max_installments == Some(0) {
            return Err(CoreError::Validation(
                "max_installments must be >= 1".into(),
            ));
        }
        if let Some(end) = parts.contribution_end_date
            && end < parts.start_date_ist
        {
            return Err(CoreError::Validation(
                "contribution_end_date must not precede start_date_ist".into(),
            ));
        }
        parts.cadence.validate()?;
        let schedule = Self {
            initial_capital: parts.initial_capital,
            periodic_amount: fixed,
            sizing: lots.map(|lots| ContributionSizing::BasketLots { lots }),
            cadence: parts.cadence,
            installments: parts.installments,
            start_date_ist: parts.start_date_ist,
            max_installments: parts.max_installments,
            contribution_end_date: parts.contribution_end_date,
            rebalance_after_sip: parts.rebalance_after_sip,
        };
        // Surface date overflow at construction.
        schedule.scheduled_dates()?;
        Ok(schedule)
    }

    /// Initial lump sum.
    pub fn initial_capital(&self) -> Money {
        self.initial_capital
    }
    /// Legacy fixed installment amount; `None` for basket-lot sizing.
    ///
    /// Breaking change (gap 0014): previously returned `Money` directly.
    pub fn periodic_amount(&self) -> Option<Money> {
        self.periodic_amount
    }
    /// Effective installment sizing.
    pub fn sizing(&self) -> ContributionSizing {
        match (self.periodic_amount, self.sizing) {
            (Some(amount), _) => ContributionSizing::FixedAmount { amount },
            (None, Some(s)) => s,
            // Unreachable by construction; lots == 0 is the inert fallback.
            (None, None) => ContributionSizing::BasketLots { lots: 0 },
        }
    }
    /// Cadence.
    pub fn cadence(&self) -> ContributionCadence {
        self.cadence
    }
    /// Total schedule length (dates), including cashless rebalance dates.
    pub fn installments(&self) -> u16 {
        self.installments
    }
    /// Start date (IST).
    pub fn start_date_ist(&self) -> NaiveDate {
        self.start_date_ist
    }
    /// Cap on cash-injecting installments.
    pub fn max_installments(&self) -> Option<u32> {
        self.max_installments
    }
    /// Last date (inclusive) on which cash is injected.
    pub fn contribution_end_date(&self) -> Option<NaiveDate> {
        self.contribution_end_date
    }
    /// Whether cashless rebalance dates are kept after cash stops.
    pub fn rebalance_after_sip(&self) -> bool {
        self.rebalance_after_sip
    }

    /// Number of cash-injecting installments (a prefix of the schedule).
    ///
    /// # Errors
    /// [`CoreError::Validation`] on date overflow.
    pub fn cash_injecting_installments(&self) -> Result<u32, CoreError> {
        let cap = self.max_installments.unwrap_or(u32::MAX);
        let end = self.contribution_end_date;
        let count = self
            .scheduled_dates()?
            .iter()
            .zip(1u32..)
            .take_while(|(d, i)| *i <= cap && end.is_none_or(|e| **d <= e))
            .count();
        u32::try_from(count).map_err(|_| overflow("installment"))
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
                day_series(start, step, n, &mut out)?;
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
                month_series(start, day, 1, n, &mut out)?;
            }
            ContributionCadence::EveryNMonths { months, day } => {
                month_series(start, day, u32::from(months), n, &mut out)?;
            }
            ContributionCadence::EveryNWeeks { weeks } => {
                day_series(start, 7 * u64::from(weeks), n, &mut out)?;
            }
            ContributionCadence::EveryNDays { days } => {
                day_series(start, u64::from(days), n, &mut out)?;
            }
        }
        Ok(out)
    }

    /// Scheduled dates rolled forward to trading days. Without
    /// `rebalance_after_sip` the schedule is truncated to the cash-injecting
    /// dates; with it, cashless rebalance dates are kept.
    ///
    /// # Errors
    /// [`CoreError::Validation`] if no trading day is found within
    /// [`MAX_ROLL_FORWARD_DAYS`] days of a scheduled date.
    pub fn expand_dates(
        &self,
        calendar: &dyn TradingCalendar,
    ) -> Result<Vec<NaiveDate>, CoreError> {
        let keep = if self.rebalance_after_sip {
            usize::from(self.installments)
        } else {
            usize::try_from(self.cash_injecting_installments()?)
                .map_err(|_| overflow("installment"))?
        };
        self.scheduled_dates()?
            .into_iter()
            .take(keep)
            .map(|d| roll_forward(d, calendar))
            .collect()
    }

    /// Materializes a fixed-amount schedule into dated cash-flow events.
    ///
    /// # Errors
    /// See [`Self::expand_dates`]; also [`CoreError::Validation`] for
    /// basket-lot sizing (use [`Self::expand_lots`]).
    pub fn expand(&self, calendar: &dyn TradingCalendar) -> Result<Vec<CashFlowEvent>, CoreError> {
        let Some(amount) = self.periodic_amount else {
            return Err(CoreError::Validation(
                "basket-lot sizing needs basket cost; use expand_lots".into(),
            ));
        };
        self.materialize(calendar, amount)
    }

    /// Materializes a basket-lot schedule; each cash-injecting installment is
    /// `lots * basket_cost`. `lots == 0` emits no periodic events.
    ///
    /// # Errors
    /// [`CoreError::Validation`] for fixed sizing or overflow;
    /// [`CoreError::CurrencyMismatch`] if `basket_cost` currency differs.
    pub fn expand_lots(
        &self,
        calendar: &dyn TradingCalendar,
        basket_cost: Money,
    ) -> Result<Vec<CashFlowEvent>, CoreError> {
        let ContributionSizing::BasketLots { lots } = self.sizing() else {
            return Err(CoreError::Validation(
                "expand_lots requires basket-lot sizing".into(),
            ));
        };
        if basket_cost.currency() != self.initial_capital.currency() {
            return Err(CoreError::CurrencyMismatch {
                left: self.initial_capital.currency(),
                right: basket_cost.currency(),
            });
        }
        let amount = basket_cost
            .amount()
            .checked_mul(Decimal::from(lots))
            .ok_or_else(|| overflow("lot amount"))?;
        let mut events = self.materialize(calendar, Money::new(amount, basket_cost.currency()))?;
        if lots == 0 {
            events.retain(|e| e.kind != CashFlowKind::Periodic);
        }
        Ok(events)
    }

    fn materialize(
        &self,
        calendar: &dyn TradingCalendar,
        amount: Money,
    ) -> Result<Vec<CashFlowEvent>, CoreError> {
        let cash = usize::try_from(self.cash_injecting_installments()?)
            .map_err(|_| overflow("installment"))?;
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
        for (i, date_ist) in dates.into_iter().take(cash).enumerate() {
            let installment = u16::try_from(i + 1).map_err(|_| overflow("installment"))?;
            out.push(CashFlowEvent {
                date_ist,
                amount,
                kind: CashFlowKind::Periodic,
                installment,
            });
        }
        Ok(out)
    }

    /// `initial + amount * cash-injecting installments` (fixed sizing only).
    ///
    /// # Errors
    /// [`CoreError::Validation`] on arithmetic overflow or basket-lot sizing
    /// (total depends on basket prices).
    pub fn total_contributed(&self) -> Result<Money, CoreError> {
        let Some(amount) = self.periodic_amount else {
            return Err(CoreError::Validation(
                "total contribution depends on basket prices".into(),
            ));
        };
        let periodic = amount
            .amount()
            .checked_mul(Decimal::from(self.cash_injecting_installments()?))
            .ok_or_else(|| overflow("total"))?;
        let total = self
            .initial_capital
            .amount()
            .checked_add(periodic)
            .ok_or_else(|| overflow("total"))?;
        Ok(Money::new(total, self.initial_capital.currency()))
    }
}

fn day_series(
    start: NaiveDate,
    step: u64,
    n: u32,
    out: &mut Vec<NaiveDate>,
) -> Result<(), CoreError> {
    for k in 0..u64::from(n) {
        let d = step
            .checked_mul(k)
            .and_then(|off| start.checked_add_days(Days::new(off)))
            .ok_or_else(|| overflow("date"))?;
        out.push(d);
    }
    Ok(())
}

fn month_series(
    start: NaiveDate,
    day: u8,
    step: u32,
    n: u32,
    out: &mut Vec<NaiveDate>,
) -> Result<(), CoreError> {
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
        let d = step
            .checked_mul(k)
            .and_then(|m| first.checked_add_months(Months::new(m)))
            .ok_or_else(|| overflow("date"))?;
        out.push(d);
    }
    Ok(())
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
