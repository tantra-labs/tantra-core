//! Tests for the recurring cash-flow schedule (gap 0012).

use chrono::{Datelike, FixedOffset, NaiveDate, Weekday};
use proptest::prelude::*;
use rust_decimal::Decimal;
use tantra_core::calendar::SessionWindow;
use tantra_core::types::Currency;
use tantra_core::{
    CashFlowKind, CashFlowSchedule, CashFlowScheduleParts, ContributionCadence, CoreError,
    MAX_INSTALLMENTS, Money, TradingCalendar,
};

struct WeekdayCal {
    holidays: Vec<NaiveDate>,
    always_closed: bool,
}

impl TradingCalendar for WeekdayCal {
    fn is_trading_day(&self, date: NaiveDate) -> bool {
        !self.always_closed
            && !matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
            && !self.holidays.contains(&date)
    }
    fn is_holiday(&self, date: NaiveDate) -> bool {
        self.holidays.contains(&date)
    }
    fn session_for_date(&self, _date: NaiveDate) -> Option<SessionWindow> {
        None
    }
    fn holidays(&self) -> Vec<NaiveDate> {
        self.holidays.clone()
    }
    fn timezone_offset(&self) -> FixedOffset {
        FixedOffset::east_opt(19_800).unwrap_or_else(|| FixedOffset::east_opt(0).unwrap())
    }
}

fn cal() -> WeekdayCal {
    WeekdayCal {
        holidays: vec![],
        always_closed: false,
    }
}

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn inr(n: i64) -> Money {
    Money::inr(Decimal::from(n))
}

fn parts(cadence: ContributionCadence, n: u16, start: NaiveDate) -> CashFlowScheduleParts {
    CashFlowScheduleParts {
        initial_capital: inr(50_000),
        periodic_amount: inr(10_000),
        cadence,
        installments: n,
        start_date_ist: start,
    }
}

#[test]
fn monthly_sip_24_installments() {
    let s = CashFlowSchedule::try_new(parts(
        ContributionCadence::MonthlyIstDay { day: 1 },
        24,
        d(2026, 12, 1),
    ))
    .unwrap();
    let events = s.expand(&cal()).unwrap();
    assert_eq!(events.len(), 25);
    assert_eq!(events[0].kind, CashFlowKind::Initial);
    assert_eq!(events[0].installment, 0);
    assert_eq!(events[24].installment, 24);
    assert_eq!(
        s.total_contributed().unwrap().amount(),
        Decimal::from(290_000)
    );
    let sum: Decimal = events.iter().map(|e| e.amount.amount()).sum();
    assert_eq!(sum, Decimal::from(290_000));
}

#[test]
fn zero_initial_has_no_initial_event() {
    let mut p = parts(ContributionCadence::Weekly, 3, d(2026, 12, 1));
    p.initial_capital = inr(0);
    let s = CashFlowSchedule::try_new(p).unwrap();
    let events = s.expand(&cal()).unwrap();
    assert_eq!(events.len(), 3);
    assert!(events.iter().all(|e| e.kind == CashFlowKind::Periodic));
}

#[test]
fn weekend_and_holiday_roll_forward() {
    // 2026-08-01 is a Saturday; 2026-09-01 is a Tuesday (holiday here).
    let c = WeekdayCal {
        holidays: vec![d(2026, 9, 1)],
        always_closed: false,
    };
    let s = CashFlowSchedule::try_new(parts(
        ContributionCadence::MonthlyIstDay { day: 1 },
        2,
        d(2026, 8, 1),
    ))
    .unwrap();
    assert_eq!(
        s.scheduled_dates().unwrap(),
        vec![d(2026, 8, 1), d(2026, 9, 1)]
    );
    assert_eq!(
        s.expand_dates(&c).unwrap(),
        vec![d(2026, 8, 3), d(2026, 9, 2)]
    );
}

#[test]
fn weekly_biweekly_quarterly_dates() {
    let w =
        CashFlowSchedule::try_new(parts(ContributionCadence::Weekly, 3, d(2026, 12, 1))).unwrap();
    assert_eq!(
        w.scheduled_dates().unwrap(),
        vec![d(2026, 12, 1), d(2026, 12, 8), d(2026, 12, 15)]
    );
    let b =
        CashFlowSchedule::try_new(parts(ContributionCadence::BiWeekly, 3, d(2026, 12, 1))).unwrap();
    assert_eq!(
        b.scheduled_dates().unwrap(),
        vec![d(2026, 12, 1), d(2026, 12, 15), d(2026, 12, 29)]
    );
    let q = CashFlowSchedule::try_new(parts(ContributionCadence::Quarterly, 3, d(2026, 1, 31)))
        .unwrap();
    assert_eq!(
        q.scheduled_dates().unwrap(),
        vec![d(2026, 1, 31), d(2026, 4, 30), d(2026, 7, 31)]
    );
}

#[test]
fn monthly_day_before_start_day_moves_to_next_month() {
    let s = CashFlowSchedule::try_new(parts(
        ContributionCadence::MonthlyIstDay { day: 5 },
        2,
        d(2026, 12, 10),
    ))
    .unwrap();
    assert_eq!(
        s.scheduled_dates().unwrap(),
        vec![d(2027, 1, 5), d(2027, 2, 5)]
    );
}

#[test]
fn validation_failures() {
    let ok = || parts(ContributionCadence::Weekly, 3, d(2026, 12, 1));
    let mut p = ok();
    p.installments = 0;
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.installments = MAX_INSTALLMENTS + 1;
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.cadence = ContributionCadence::MonthlyIstDay { day: 29 };
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.cadence = ContributionCadence::MonthlyIstDay { day: 0 };
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.periodic_amount = inr(0);
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.initial_capital = inr(-1);
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.periodic_amount = Money::new(Decimal::from(10), Currency::Usd);
    assert!(matches!(
        CashFlowSchedule::try_new(p),
        Err(CoreError::CurrencyMismatch { .. })
    ));
}

#[test]
fn roll_forward_is_bounded() {
    let c = WeekdayCal {
        holidays: vec![],
        always_closed: true,
    };
    let s =
        CashFlowSchedule::try_new(parts(ContributionCadence::Weekly, 1, d(2026, 12, 1))).unwrap();
    let err = s.expand_dates(&c).unwrap_err();
    assert!(err.to_string().contains("no trading day within 31 days"));
}

fn json() -> serde_json::Value {
    serde_json::json!({
        "initial_capital": {"amount": "0", "currency": "Inr"},
        "periodic_amount": {"amount": "10000", "currency": "Inr"},
        "cadence": {"kind": "monthly_ist_day", "day": 1},
        "installments": 24,
        "start_date_ist": "2026-12-01"
    })
}

#[test]
fn json_round_trip_and_rejections() {
    let s: CashFlowSchedule = serde_json::from_value(json()).unwrap();
    assert_eq!(serde_json::to_value(s).unwrap(), json());

    let mut v = json();
    v["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<CashFlowSchedule>(v).is_err());

    let mut v = json();
    v["cadence"]["day"] = serde_json::json!(29);
    assert!(serde_json::from_value::<CashFlowSchedule>(v).is_err());
}

fn cadence_strategy() -> impl Strategy<Value = ContributionCadence> {
    prop_oneof![
        Just(ContributionCadence::Weekly),
        Just(ContributionCadence::BiWeekly),
        Just(ContributionCadence::Quarterly),
        (1u8..=28).prop_map(|day| ContributionCadence::MonthlyIstDay { day }),
    ]
}

proptest! {
    #[test]
    fn expansion_invariants(
        cadence in cadence_strategy(),
        n in 1u16..=60,
        offset in 0i64..3650,
        initial in 0i64..1_000_000,
        amount in 1i64..1_000_000,
    ) {
        let start = d(2024, 1, 1) + chrono::Duration::days(offset);
        let s = CashFlowSchedule::try_new(CashFlowScheduleParts {
            initial_capital: inr(initial),
            periodic_amount: inr(amount),
            cadence,
            installments: n,
            start_date_ist: start,
        }).unwrap();
        let c = cal();
        let raw = s.scheduled_dates().unwrap();
        let rolled = s.expand_dates(&c).unwrap();
        prop_assert_eq!(rolled.len(), usize::from(n));
        prop_assert!(rolled.windows(2).all(|w| w[0] <= w[1]));
        for (r, x) in raw.iter().zip(rolled.iter()) {
            prop_assert!(c.is_trading_day(*x));
            prop_assert!(x >= r);
        }
        prop_assert_eq!(
            s.total_contributed().unwrap().amount(),
            Decimal::from(initial) + Decimal::from(amount) * Decimal::from(n)
        );
    }
}

#[test]
fn cadence_standalone_deserialize_rejects_out_of_range_day() {
    use tantra_core::ContributionCadence;
    for day in [0, 29] {
        let json = format!(r#"{{"kind":"monthly_ist_day","day":{day}}}"#);
        assert!(serde_json::from_str::<ContributionCadence>(&json).is_err());
    }
    let ok: ContributionCadence =
        serde_json::from_str(r#"{"kind":"monthly_ist_day","day":28}"#).expect("valid");
    assert_eq!(ok, ContributionCadence::MonthlyIstDay { day: 28 });
}
