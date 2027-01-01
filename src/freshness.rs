//! Mark-freshness policy: how stale marks may be before valuation or
//! rebalance fails closed. Pure and clock-free (tantra-core gap 0026 item 1).

use chrono::{DateTime, Days, NaiveDate, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::InstrumentId;
use crate::calendar::TradingCalendar;
use crate::wire::{DataQuality, Provenance};

/// Upper bound on days scanned by [`trading_sessions_between`].
const MAX_SCAN_DAYS: u32 = 3660;

/// How stale marks may be before valuation/rebalance fails closed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "mode", rename_all = "snake_case", deny_unknown_fields)]
pub enum FreshnessPolicy {
    /// Marks may lag the latest completed session by at most this many sessions.
    RequireLatestSession {
        /// Maximum tolerated session lag (0 = latest session only).
        max_lag_sessions: u32,
    },
    /// Stale marks are tolerated (optionally up to a bound).
    AllowStale {
        /// Maximum tolerated session lag; `None` means any lag.
        #[serde(default)]
        max_lag_sessions: Option<u32>,
    },
}

impl Default for FreshnessPolicy {
    fn default() -> Self {
        Self::RequireLatestSession {
            max_lag_sessions: 0,
        }
    }
}

impl FreshnessPolicy {
    /// The session-lag limit, `None` when unbounded.
    #[must_use]
    pub fn max_lag_sessions(&self) -> Option<u32> {
        match self {
            Self::RequireLatestSession { max_lag_sessions } => Some(*max_lag_sessions),
            Self::AllowStale { max_lag_sessions } => *max_lag_sessions,
        }
    }

    /// Evaluate marks against this policy. `Unavailable` marks are always
    /// lagging (fail closed).
    #[must_use]
    pub fn evaluate(&self, marks: &[MarkFreshness]) -> FreshnessReport {
        let limit = self.max_lag_sessions();
        let mut lagging: Vec<InstrumentId> = marks
            .iter()
            .filter(|m| {
                m.provenance.quality == DataQuality::Unavailable
                    || limit.is_some_and(|l| m.session_lag > l)
            })
            .map(|m| m.instrument.clone())
            .collect();
        lagging.sort();
        lagging.dedup();
        FreshnessReport {
            policy: *self,
            max_session_lag: marks.iter().map(|m| m.session_lag).max().unwrap_or(0),
            oldest_mark_as_of: marks.iter().map(|m| m.provenance.as_of).min(),
            lagging,
        }
    }
}

/// One instrument's mark age. `session_lag` = completed NSE sessions between
/// the mark's session and the latest completed session (0 = current).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MarkFreshness {
    /// Instrument the mark belongs to.
    pub instrument: InstrumentId,
    /// Completed sessions between the mark and the latest session.
    pub session_lag: u32,
    /// Where the mark came from and how good it is.
    pub provenance: Provenance,
}

/// Result of evaluating marks against a policy.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct FreshnessReport {
    /// Policy evaluated.
    pub policy: FreshnessPolicy,
    /// Largest session lag among the marks (0 when none).
    pub max_session_lag: u32,
    /// Earliest mark `as_of`; absent when there are no marks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oldest_mark_as_of: Option<DateTime<Utc>>,
    /// Instruments violating the policy (sorted, deduplicated).
    pub lagging: Vec<InstrumentId>,
}

impl FreshnessReport {
    /// True when no instrument is lagging.
    #[must_use]
    pub fn is_fresh(&self) -> bool {
        self.lagging.is_empty()
    }
}

/// Count trading sessions in `(from_exclusive, to_inclusive]`; 0 when
/// `to <= from`. Scans at most 3660 days; a longer span returns `u32::MAX` (fail closed).
#[must_use]
pub fn trading_sessions_between(
    calendar: &dyn TradingCalendar,
    from_exclusive: NaiveDate,
    to_inclusive: NaiveDate,
) -> u32 {
    let mut count = 0u32;
    let mut day = from_exclusive;
    for _ in 0..MAX_SCAN_DAYS {
        let Some(next) = day.checked_add_days(Days::new(1)) else {
            break;
        };
        if next > to_inclusive {
            return count;
        }
        day = next;
        if calendar.is_trading_day(day) {
            count += 1;
        }
    }
    // The span is longer than the scan window: saturate so the mark reads as maximally stale
    // (fail closed) rather than undercounting.
    u32::MAX
}
