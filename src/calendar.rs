//! Exchange trading calendar interface and session specifications.
//!
//! Hexagonal port interface ([`TradingCalendar`]) decoupling trading engines,
//! risk gates, and backtesters from specific exchange holiday tables and session hours.

use chrono::{DateTime, FixedOffset, NaiveDate, NaiveTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::{CoreError, SessionViolation};

/// Upper bound (days) for forward/backward day scans so an all-closed
/// calendar cannot loop forever.
const MAX_SCAN_DAYS: u32 = 3660;

/// Kind of trading session within a trading day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum SessionKind {
    /// Regular continuous trading.
    #[default]
    Regular,
    /// Pre-open order collection / call auction.
    PreOpen,
    /// Closing auction session.
    ClosingAuction,
    /// Special session (e.g. Muhurat trading).
    Special,
}

/// Session window on a trading date, half-open `[open, close)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct SessionWindow {
    /// Session opening time (local exchange time), inclusive.
    pub open: NaiveTime,
    /// Session closing time (local exchange time), exclusive.
    pub close: NaiveTime,
    /// Session kind (defaults to `regular` for legacy payloads).
    #[serde(default)]
    pub kind: SessionKind,
    /// True when the window wraps past midnight (`close < open`); the part
    /// after midnight belongs to the next calendar date.
    #[serde(default)]
    pub overnight: bool,
}

impl SessionWindow {
    /// Create a regular, non-overnight window without validation
    /// (kept for compatibility; prefer [`SessionWindow::try_new`]).
    pub const fn new(open: NaiveTime, close: NaiveTime) -> Self {
        Self {
            open,
            close,
            kind: SessionKind::Regular,
            overnight: false,
        }
    }

    /// Create a validated window. Non-overnight requires `open < close`;
    /// overnight requires `close < open`.
    pub fn try_new(
        open: NaiveTime,
        close: NaiveTime,
        kind: SessionKind,
        overnight: bool,
    ) -> Result<Self, CoreError> {
        if overnight {
            if close >= open {
                return Err(CoreError::InvalidSession(
                    SessionViolation::OvernightNotWrapping,
                ));
            }
        } else if open >= close {
            return Err(CoreError::InvalidSession(
                SessionViolation::CloseNotAfterOpen,
            ));
        }
        Ok(Self {
            open,
            close,
            kind,
            overnight,
        })
    }

    /// Half-open containment of a local time. Non-overnight: `open <= t < close`;
    /// overnight: `t >= open || t < close`.
    pub fn contains(&self, time: NaiveTime) -> bool {
        if self.overnight {
            time >= self.open || time < self.close
        } else {
            time >= self.open && time < self.close
        }
    }
}

/// Abstract exchange / venue trading calendar interface.
///
/// Object-safe for dynamic dispatch (`Arc<dyn TradingCalendar>`).
/// Zero-I/O: calendar state and rules are in-memory and deterministic.
pub trait TradingCalendar: Send + Sync {
    /// Check if a date is a recognized trading day (open session).
    fn is_trading_day(&self, date: NaiveDate) -> bool;

    /// Check if a date is a declared market holiday.
    fn is_holiday(&self, date: NaiveDate) -> bool;

    /// Get the applicable single session window for a date, if any.
    #[deprecated(note = "use `sessions_for_date`; kept as a shim for one release")]
    fn session_for_date(&self, date: NaiveDate) -> Option<SessionWindow>;

    /// All session windows (pre-open, regular, auction, special) starting on
    /// `date`. Default delegates to the legacy [`Self::session_for_date`].
    fn sessions_for_date(&self, date: NaiveDate) -> Vec<SessionWindow> {
        #[allow(deprecated)]
        self.session_for_date(date).into_iter().collect()
    }

    /// Declared holiday dates as a flat list.
    fn holidays(&self) -> Vec<NaiveDate>;

    /// Local market timezone offset relative to UTC.
    fn timezone_offset(&self) -> FixedOffset;

    /// IANA timezone id of the venue (for schemas/display). Defaults to
    /// `"UTC"`; implementors SHOULD override (e.g. `"Asia/Kolkata"`).
    fn venue_tz(&self) -> &'static str {
        "UTC"
    }

    /// Check if a UTC timestamp falls within open market hours.
    ///
    /// Overnight windows of the previous local date that spill past midnight
    /// are honoured.
    fn is_market_open(&self, utc_time: DateTime<Utc>) -> bool {
        let local = utc_time.with_timezone(&self.timezone_offset());
        let date = local.date_naive();
        let time = local.time();
        let today = self.sessions_for_date(date).into_iter().any(|w| {
            if w.overnight {
                time >= w.open
            } else {
                w.contains(time)
            }
        });
        if today {
            return true;
        }
        date.pred_opt().is_some_and(|prev| {
            self.sessions_for_date(prev)
                .into_iter()
                .any(|w| w.overnight && time < w.close)
        })
    }

    /// Find the next trading day strictly after `date`. If none is found within
    /// ~10 years, returns `date` unchanged (never loops forever).
    fn next_trading_day(&self, date: NaiveDate) -> NaiveDate {
        let mut d = date;
        for _ in 0..MAX_SCAN_DAYS {
            match d.succ_opt() {
                Some(n) => d = n,
                None => return date,
            }
            if self.is_trading_day(d) {
                return d;
            }
        }
        date
    }

    /// Find the previous trading day strictly before `date`. If none is found
    /// within ~10 years, returns `date` unchanged.
    fn prev_trading_day(&self, date: NaiveDate) -> NaiveDate {
        let mut d = date;
        for _ in 0..MAX_SCAN_DAYS {
            match d.pred_opt() {
                Some(n) => d = n,
                None => return date,
            }
            if self.is_trading_day(d) {
                return d;
            }
        }
        date
    }

    /// Count trading days in the half-open range `[from, to)`; 0 if `to <= from`.
    fn trading_days_between(&self, from: NaiveDate, to: NaiveDate) -> u32 {
        let mut count = 0u32;
        let mut d = from;
        while d < to {
            if self.is_trading_day(d) {
                count = count.saturating_add(1);
            }
            match d.succ_opt() {
                Some(n) => d = n,
                None => break,
            }
        }
        count
    }

    /// Move `n` trading days forward (`n > 0`) or backward (`n < 0`);
    /// `n == 0` returns `date`.
    fn add_trading_days(&self, date: NaiveDate, n: i32) -> NaiveDate {
        let mut d = date;
        for _ in 0..n.unsigned_abs() {
            d = if n > 0 {
                self.next_trading_day(d)
            } else {
                self.prev_trading_day(d)
            };
        }
        d
    }
}

/// Forwards every [`TradingCalendar`] method (including overridable provided
/// ones) through a pointer type so `Arc<dyn TradingCalendar>` and `&C` satisfy
/// `C: TradingCalendar` bounds in downstream blanket impls.
macro_rules! forward_trading_calendar {
    ($($ptr:ty),+) => {$(
        impl<T: TradingCalendar + ?Sized> TradingCalendar for $ptr {
            fn is_trading_day(&self, date: NaiveDate) -> bool {
                (**self).is_trading_day(date)
            }
            fn is_holiday(&self, date: NaiveDate) -> bool {
                (**self).is_holiday(date)
            }
            #[allow(deprecated)]
            fn session_for_date(&self, date: NaiveDate) -> Option<SessionWindow> {
                (**self).session_for_date(date)
            }
            fn sessions_for_date(&self, date: NaiveDate) -> Vec<SessionWindow> {
                (**self).sessions_for_date(date)
            }
            fn holidays(&self) -> Vec<NaiveDate> {
                (**self).holidays()
            }
            fn timezone_offset(&self) -> FixedOffset {
                (**self).timezone_offset()
            }
            fn venue_tz(&self) -> &'static str {
                (**self).venue_tz()
            }
            fn is_market_open(&self, utc_time: DateTime<Utc>) -> bool {
                (**self).is_market_open(utc_time)
            }
            fn next_trading_day(&self, date: NaiveDate) -> NaiveDate {
                (**self).next_trading_day(date)
            }
            fn prev_trading_day(&self, date: NaiveDate) -> NaiveDate {
                (**self).prev_trading_day(date)
            }
            fn trading_days_between(&self, from: NaiveDate, to: NaiveDate) -> u32 {
                (**self).trading_days_between(from, to)
            }
            fn add_trading_days(&self, date: NaiveDate, n: i32) -> NaiveDate {
                (**self).add_trading_days(date, n)
            }
        }
    )+};
}

forward_trading_calendar!(std::sync::Arc<T>, &T, Box<T>);
