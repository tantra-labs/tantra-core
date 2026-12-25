//! Contract tests for the session model and day navigation (gap 0007).

use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};
use proptest::prelude::*;
use tantra_core::{CoreError, SessionKind, SessionViolation, SessionWindow, TradingCalendar};

fn t(h: u32, m: u32) -> NaiveTime {
    NaiveTime::from_hms_opt(h, m, 0).unwrap()
}
fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

/// Weekday calendar with holidays and a table of sessions per weekday.
struct TableCal {
    holidays: Vec<NaiveDate>,
    sessions: Vec<SessionWindow>,
}

impl TradingCalendar for TableCal {
    fn is_trading_day(&self, date: NaiveDate) -> bool {
        !matches!(date.weekday(), Weekday::Sat | Weekday::Sun) && !self.is_holiday(date)
    }
    fn is_holiday(&self, date: NaiveDate) -> bool {
        self.holidays.contains(&date)
    }
    fn sessions_for_date(&self, date: NaiveDate) -> Vec<SessionWindow> {
        if self.is_trading_day(date) {
            self.sessions.clone()
        } else {
            vec![]
        }
    }
    fn holidays(&self) -> Vec<NaiveDate> {
        self.holidays.clone()
    }
    fn timezone_offset(&self) -> FixedOffset {
        FixedOffset::east_opt(0).unwrap()
    }
}

/// Implements only the required methods, so the trait's provided methods are exercised.
struct MinimalCal;
impl TradingCalendar for MinimalCal {
    fn is_trading_day(&self, date: NaiveDate) -> bool {
        !matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
    }
    fn is_holiday(&self, _date: NaiveDate) -> bool {
        false
    }
    fn sessions_for_date(&self, date: NaiveDate) -> Vec<SessionWindow> {
        if self.is_trading_day(date) {
            vec![SessionWindow::new(t(9, 15), t(15, 30))]
        } else {
            vec![]
        }
    }
    fn holidays(&self) -> Vec<NaiveDate> {
        vec![]
    }
    fn timezone_offset(&self) -> FixedOffset {
        FixedOffset::east_opt(19_800).unwrap()
    }
}

struct NeverOpen;
impl TradingCalendar for NeverOpen {
    fn is_trading_day(&self, _: NaiveDate) -> bool {
        false
    }
    fn is_holiday(&self, _: NaiveDate) -> bool {
        true
    }
    fn sessions_for_date(&self, _: NaiveDate) -> Vec<SessionWindow> {
        vec![]
    }
    fn holidays(&self) -> Vec<NaiveDate> {
        vec![]
    }
    fn timezone_offset(&self) -> FixedOffset {
        FixedOffset::east_opt(0).unwrap()
    }
}

fn utc(date: NaiveDate, h: u32, m: u32) -> DateTime<Utc> {
    Utc.from_utc_datetime(&date.and_time(t(h, m)))
}

#[test]
fn half_open_boundaries() {
    let w = SessionWindow::new(t(9, 15), t(15, 30));
    assert!(w.contains(t(9, 15)));
    assert!(w.contains(t(15, 29)));
    assert!(!w.contains(t(15, 30)));
    assert!(!w.contains(t(9, 14)));
}

#[test]
fn overnight_mcx_style_and_wrap() {
    let mcx = SessionWindow::try_new(t(17, 0), t(23, 55), SessionKind::Regular, false).unwrap();
    assert!(mcx.contains(t(17, 0)));
    assert!(mcx.contains(t(23, 54)));
    assert!(!mcx.contains(t(23, 55)));
    let wrap = SessionWindow::try_new(t(23, 0), t(2, 0), SessionKind::Special, true).unwrap();
    assert!(wrap.overnight);
    assert!(wrap.contains(t(23, 0)));
    assert!(wrap.contains(t(0, 30)));
    assert!(wrap.contains(t(1, 59)));
    assert!(!wrap.contains(t(2, 0)));
    assert!(!wrap.contains(t(12, 0)));
}

#[test]
fn try_new_rejections() {
    let k = SessionKind::Regular;
    assert!(matches!(
        SessionWindow::try_new(t(15, 30), t(9, 15), k, false),
        Err(CoreError::InvalidSession(
            SessionViolation::CloseNotAfterOpen
        ))
    ));
    assert!(matches!(
        SessionWindow::try_new(t(9, 0), t(9, 0), k, false),
        Err(CoreError::InvalidSession(
            SessionViolation::CloseNotAfterOpen
        ))
    ));
    assert!(matches!(
        SessionWindow::try_new(t(9, 0), t(9, 0), k, true),
        Err(CoreError::InvalidSession(
            SessionViolation::OvernightNotWrapping
        ))
    ));
    assert!(matches!(
        SessionWindow::try_new(t(9, 0), t(15, 0), k, true),
        Err(CoreError::InvalidSession(
            SessionViolation::OvernightNotWrapping
        ))
    ));
}

#[test]
fn legacy_json_deserializes_with_defaults() {
    let w: SessionWindow =
        serde_json::from_str(r#"{"open":"09:15:00","close":"15:30:00"}"#).unwrap();
    assert_eq!(w, SessionWindow::new(t(9, 15), t(15, 30)));
    assert_eq!(w.kind, SessionKind::Regular);
    assert!(!w.overnight);
    let v = serde_json::to_value(SessionKind::ClosingAuction).unwrap();
    assert_eq!(v, "closing_auction");
}

#[test]
fn is_market_open_half_open_and_multi_session() {
    let cal = TableCal {
        holidays: vec![],
        sessions: vec![
            SessionWindow::try_new(t(9, 0), t(9, 15), SessionKind::PreOpen, false).unwrap(),
            SessionWindow::new(t(9, 15), t(15, 30)),
        ],
    };
    let mon = d(2026, 12, 7);
    assert!(cal.is_market_open(utc(mon, 9, 15)));
    assert!(cal.is_market_open(utc(mon, 9, 0)));
    assert!(!cal.is_market_open(utc(mon, 15, 30)));
    assert!(!cal.is_market_open(utc(d(2026, 12, 5), 10, 0)));
}

#[test]
fn overnight_spills_into_next_calendar_day() {
    let cal = TableCal {
        holidays: vec![],
        sessions: vec![
            SessionWindow::try_new(t(23, 0), t(2, 0), SessionKind::Regular, true).unwrap(),
        ],
    };
    // Thursday 23:30 open, Friday 01:00 open (spill), Friday 02:00 closed.
    assert!(cal.is_market_open(utc(d(2026, 12, 10), 23, 30)));
    assert!(cal.is_market_open(utc(d(2026, 12, 11), 1, 0)));
    assert!(!cal.is_market_open(utc(d(2026, 12, 11), 2, 0)));
    // Saturday 01:00 spills from Friday's session; Sunday 01:00 does not (Sat is closed).
    assert!(cal.is_market_open(utc(d(2026, 12, 12), 1, 0)));
    assert!(!cal.is_market_open(utc(d(2026, 12, 13), 1, 0)));
}

#[test]
fn provided_methods_build_on_sessions_for_date() {
    let cal = MinimalCal;
    let fri = d(2026, 12, 4);
    assert_eq!(
        cal.sessions_for_date(fri),
        vec![SessionWindow::new(t(9, 15), t(15, 30))]
    );
    assert_eq!(
        cal.sessions_for_date(fri).first(),
        Some(&SessionWindow::new(t(9, 15), t(15, 30)))
    );
    assert!(cal.sessions_for_date(d(2026, 12, 5)).is_empty());
    assert_eq!(cal.venue_tz(), "UTC");
    assert_eq!(cal.next_trading_day(fri), d(2026, 12, 7));
    // 09:15 IST = 03:45 UTC
    assert!(cal.is_market_open(utc(fri, 3, 45)));
    // 15:30 IST = 10:00 UTC closed
    assert!(!cal.is_market_open(utc(fri, 10, 0)));
}

#[test]
fn navigation_over_weekend_and_holiday() {
    let cal = TableCal {
        holidays: vec![d(2026, 12, 8)], // Tuesday
        sessions: vec![SessionWindow::new(t(9, 15), t(15, 30))],
    };
    assert_eq!(cal.next_trading_day(d(2026, 12, 4)), d(2026, 12, 7));
    assert_eq!(cal.next_trading_day(d(2026, 12, 7)), d(2026, 12, 9));
    assert_eq!(cal.prev_trading_day(d(2026, 12, 9)), d(2026, 12, 7));
    assert_eq!(cal.prev_trading_day(d(2026, 12, 7)), d(2026, 12, 4));
    // [Fri 4, Wed 9): Fri, Mon = 2 (Tue holiday, weekend closed)
    assert_eq!(cal.trading_days_between(d(2026, 12, 4), d(2026, 12, 9)), 2);
    assert_eq!(cal.trading_days_between(d(2026, 12, 9), d(2026, 12, 4)), 0);
    assert_eq!(cal.trading_days_between(d(2026, 12, 4), d(2026, 12, 4)), 0);
    assert_eq!(cal.add_trading_days(d(2026, 12, 4), 2), d(2026, 12, 9));
    assert_eq!(cal.add_trading_days(d(2026, 12, 9), -2), d(2026, 12, 4));
    assert_eq!(cal.add_trading_days(d(2026, 12, 4), 0), d(2026, 12, 4));
}

#[test]
fn navigation_terminates_on_all_closed_calendar() {
    let cal = NeverOpen;
    let day = d(2026, 12, 7);
    let n = cal.next_trading_day(day);
    assert!(n >= day);
    let p = cal.prev_trading_day(day);
    assert!(p <= day);
}

proptest! {
    #[test]
    fn next_is_strictly_increasing_and_trading(offset in 0i64..4000) {
        let cal = TableCal {
            holidays: vec![d(2026, 12, 8), d(2026, 12, 25), d(2027, 1, 26)],
            sessions: vec![SessionWindow::new(t(9, 15), t(15, 30))],
        };
        let date = d(2026, 1, 1) + chrono::Duration::days(offset);
        let n = cal.next_trading_day(date);
        prop_assert!(n > date);
        prop_assert!(cal.is_trading_day(n));
        // Nothing trading strictly between.
        let mut x = date + chrono::Duration::days(1);
        while x < n {
            prop_assert!(!cal.is_trading_day(x));
            x += chrono::Duration::days(1);
        }
        let p = cal.prev_trading_day(n);
        prop_assert!(p < n);
        prop_assert!(p >= date || !cal.is_trading_day(date));
        prop_assert!(cal.is_trading_day(p));
        prop_assert_eq!(cal.trading_days_between(p, n), 1);
    }

    #[test]
    fn try_new_total_order(oh in 0u32..24, om in 0u32..60, ch in 0u32..24, cm in 0u32..60, overnight: bool) {
        let (o, c) = (t(oh, om), t(ch, cm));
        let r = SessionWindow::try_new(o, c, SessionKind::Regular, overnight);
        let valid = if overnight { c < o } else { o < c };
        prop_assert_eq!(r.is_ok(), valid);
    }
}

/// Shared vectors (gap 0007): which IST day an instant belongs to. The same file is read by
/// `tantra-risk` and the `tantra-ffi` pytest suite.
#[test]
fn ist_trading_day_golden_vectors() {
    #[derive(serde::Deserialize)]
    struct Case {
        label: String,
        instant: DateTime<Utc>,
        ist_date: NaiveDate,
    }
    #[derive(serde::Deserialize)]
    struct Golden {
        cases: Vec<Case>,
    }
    let g: Golden = serde_json::from_str(include_str!("golden/ist_trading_day.json")).unwrap();
    assert!(g.cases.len() >= 10);
    let ist = FixedOffset::east_opt(19_800).unwrap();
    for c in g.cases {
        assert_eq!(
            c.instant.with_timezone(&ist).date_naive(),
            c.ist_date,
            "{}",
            c.label
        );
    }
}
