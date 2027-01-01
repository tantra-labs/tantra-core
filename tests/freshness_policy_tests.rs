//! Freshness policy tests (gap 0026 item 1).
use chrono::{DateTime, Datelike, FixedOffset, NaiveDate, Utc, Weekday};
use tantra_core::*;

struct WeekCal;
impl TradingCalendar for WeekCal {
    fn is_trading_day(&self, d: NaiveDate) -> bool {
        !matches!(d.weekday(), Weekday::Sat | Weekday::Sun)
    }
    fn is_holiday(&self, _d: NaiveDate) -> bool {
        false
    }
    fn sessions_for_date(&self, _d: NaiveDate) -> Vec<SessionWindow> {
        vec![]
    }
    fn holidays(&self) -> Vec<NaiveDate> {
        vec![]
    }
    fn timezone_offset(&self) -> FixedOffset {
        FixedOffset::east_opt(19800).unwrap()
    }
}

fn ts(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

fn mark(sym: &str, lag: u32, q: DataQuality, at: &str) -> MarkFreshness {
    MarkFreshness {
        instrument: InstrumentId::parse_qualified(&format!("NSE:{}", sym)).unwrap(),
        session_lag: lag,
        provenance: Provenance::new("t", q, ts(at)),
    }
}

#[test]
fn default_and_wire_shape() {
    let p = FreshnessPolicy::default();
    assert_eq!(
        p,
        FreshnessPolicy::RequireLatestSession {
            max_lag_sessions: 0
        }
    );
    let v = serde_json::to_string(&p).unwrap();
    assert_eq!(
        v,
        r#"{"mode":"require_latest_session","max_lag_sessions":0}"#
    );
    assert_eq!(serde_json::from_str::<FreshnessPolicy>(&v).unwrap(), p);
    let a = FreshnessPolicy::AllowStale {
        max_lag_sessions: None,
    };
    let back: FreshnessPolicy = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
    assert_eq!(back, a);
    assert!(serde_json::from_str::<FreshnessPolicy>(r#"{"mode":"allow_stale","x":1}"#).is_err());
}

#[test]
fn evaluate_rules() {
    let d = FreshnessPolicy::default();
    let r = d.evaluate(&[]);
    assert!(r.is_fresh());
    assert_eq!(r.max_session_lag, 0);
    assert!(r.oldest_mark_as_of.is_none());

    let m = [mark("A", 1, DataQuality::Delayed, "2026-01-02T00:00:00Z")];
    assert!(!d.evaluate(&m).is_fresh());
    assert!(
        FreshnessPolicy::RequireLatestSession {
            max_lag_sessions: 1
        }
        .evaluate(&m)
        .is_fresh()
    );
    assert!(
        FreshnessPolicy::AllowStale {
            max_lag_sessions: None
        }
        .evaluate(&m)
        .is_fresh()
    );

    let u = [mark(
        "A",
        0,
        DataQuality::Unavailable,
        "2026-01-02T00:00:00Z",
    )];
    assert!(
        !FreshnessPolicy::AllowStale {
            max_lag_sessions: None
        }
        .evaluate(&u)
        .is_fresh()
    );
}

#[test]
fn lagging_sorted_deduped_and_oldest_min() {
    let marks = [
        mark("ZED", 2, DataQuality::Live, "2026-01-05T00:00:00Z"),
        mark("ABC", 3, DataQuality::Live, "2026-01-03T00:00:00Z"),
        mark("ZED", 2, DataQuality::Live, "2026-01-05T00:00:00Z"),
    ];
    let r = FreshnessPolicy::default().evaluate(&marks);
    assert_eq!(
        r.lagging,
        vec![
            InstrumentId::parse_qualified(&format!("NSE:{}", "ABC")).unwrap(),
            InstrumentId::parse_qualified(&format!("NSE:{}", "ZED")).unwrap()
        ]
    );
    assert_eq!(r.max_session_lag, 3);
    assert_eq!(r.oldest_mark_as_of, Some(ts("2026-01-03T00:00:00Z")));
    let j = serde_json::to_string(&r).unwrap();
    assert_eq!(serde_json::from_str::<FreshnessReport>(&j).unwrap(), r);
}

#[test]
fn sessions_between() {
    let fri = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
    let mon = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
    let mon2 = NaiveDate::from_ymd_opt(2026, 1, 12).unwrap();
    assert_eq!(trading_sessions_between(&WeekCal, fri, mon), 1);
    assert_eq!(trading_sessions_between(&WeekCal, mon, mon), 0);
    assert_eq!(trading_sessions_between(&WeekCal, mon, fri), 0);
    assert_eq!(trading_sessions_between(&WeekCal, mon, mon2), 5);
}

/// A span longer than the scan window saturates (fail closed) instead of undercounting.
#[test]
fn sessions_between_saturates_past_window() {
    let from = NaiveDate::from_ymd_opt(2000, 1, 3).unwrap();
    let to = NaiveDate::from_ymd_opt(2026, 1, 5).unwrap();
    assert_eq!(trading_sessions_between(&WeekCal, from, to), u32::MAX);
    assert!(
        FreshnessPolicy::RequireLatestSession {
            max_lag_sessions: 100_000
        }
        .max_lag_sessions()
        .is_some_and(|l| trading_sessions_between(&WeekCal, from, to) > l)
    );
}
