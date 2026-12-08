//! Gap 0006 core side: one `PriceBand` and one calendar surface that
//! downstream traits can blanket-impl over (`Arc<dyn TradingCalendar>`).
#![allow(deprecated)]

use std::sync::Arc;

use chrono::{Datelike, FixedOffset, NaiveDate, NaiveTime, Weekday};
use proptest::prelude::*;
use rust_decimal::Decimal;
use tantra_core::{Price, PriceBand, SessionWindow, TradingCalendar};

struct Nse;
impl TradingCalendar for Nse {
    fn is_trading_day(&self, date: NaiveDate) -> bool {
        !matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
    }
    fn is_holiday(&self, _: NaiveDate) -> bool {
        false
    }
    fn session_for_date(&self, _: NaiveDate) -> Option<SessionWindow> {
        None
    }
    fn sessions_for_date(&self, date: NaiveDate) -> Vec<SessionWindow> {
        if self.is_trading_day(date) {
            vec![SessionWindow::new(
                NaiveTime::from_hms_opt(9, 15, 0).unwrap(),
                NaiveTime::from_hms_opt(15, 30, 0).unwrap(),
            )]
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
    fn venue_tz(&self) -> &'static str {
        "Asia/Kolkata"
    }
}

/// What a downstream `MarketCalendar` supertrait + blanket impl looks like.
trait Downstream: TradingCalendar {
    fn label(&self) -> String {
        format!("{}:{}", self.venue_tz(), self.holidays().len())
    }
}
impl<T: TradingCalendar + ?Sized> Downstream for T {}

fn use_generic<C: TradingCalendar + ?Sized>(c: &C, d: NaiveDate) -> NaiveDate {
    c.next_trading_day(d)
}

#[test]
fn arc_dyn_calendar_is_usable_generically_and_via_blanket_trait() {
    let cal: Arc<dyn TradingCalendar> = Arc::new(Nse);
    let fri = NaiveDate::from_ymd_opt(2026, 12, 4).unwrap();
    let mon = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
    assert_eq!(use_generic(&cal, fri), mon);
    assert_eq!(cal.label(), "Asia/Kolkata:0");
    let sessions = TradingCalendar::sessions_for_date(&cal, fri);
    assert_eq!(sessions.len(), 1);
    assert_eq!(TradingCalendar::venue_tz(&cal), "Asia/Kolkata");
}

#[test]
fn price_band_golden_contains_is_inclusive() {
    let px = |s: &str| Price::try_new(s.parse().unwrap()).unwrap();
    let b = PriceBand::try_new(px("95.00"), px("105.00"), px("100.00")).unwrap();
    assert!(b.contains(px("95.00")) && b.contains(px("105.00")));
    assert!(!b.contains(px("94.99")) && !b.contains(px("105.01")));
}

proptest! {
    #[test]
    fn price_band_contains_iff_within(lo in 1i64..10_000, w in 0i64..10_000, p in 0i64..30_000) {
        let lower = Price::try_new(Decimal::new(lo, 2)).unwrap();
        let upper = Price::try_new(Decimal::new(lo + w, 2)).unwrap();
        let probe = Price::try_new(Decimal::new(p, 2)).unwrap();
        let band = PriceBand::try_new(lower, upper, lower).unwrap();
        prop_assert_eq!(band.contains(probe), p >= lo && p <= lo + w);
    }
}
