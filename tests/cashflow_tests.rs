//! Tests for the recurring cash-flow schedule (gap 0012).

use chrono::{Datelike, FixedOffset, NaiveDate, Weekday};
use proptest::prelude::*;
use rust_decimal::Decimal;
use tantra_core::calendar::SessionWindow;
use tantra_core::types::Currency;
use tantra_core::{
    CashFlowKind, CashFlowSchedule, CashFlowScheduleParts, ContributionCadence, ContributionSizing,
    CoreError, MAX_INSTALLMENTS, Money, TradingCalendar,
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
        periodic_amount: Some(inr(10_000)),
        sizing: None,
        cadence,
        installments: n,
        start_date_ist: start,
        max_installments: None,
        contribution_end_date: None,
        rebalance_after_sip: false,
    }
}

fn lot_parts(
    cadence: ContributionCadence,
    n: u16,
    start: NaiveDate,
    lots: u32,
) -> CashFlowScheduleParts {
    let mut p = parts(cadence, n, start);
    p.periodic_amount = None;
    p.sizing = Some(ContributionSizing::BasketLots { lots });
    p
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
    p.periodic_amount = Some(inr(0));
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.initial_capital = inr(-1);
    assert!(CashFlowSchedule::try_new(p).is_err());
    let mut p = ok();
    p.periodic_amount = Some(Money::new(Decimal::from(10), Currency::Usd));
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
        (1u8..=12).prop_map(|weeks| ContributionCadence::EveryNWeeks { weeks }),
        (1u8..=12, 1u8..=28)
            .prop_map(|(months, day)| ContributionCadence::EveryNMonths { months, day }),
        (1u16..=400).prop_map(|days| ContributionCadence::EveryNDays { days }),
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
            periodic_amount: Some(inr(amount)),
            sizing: None,
            cadence,
            installments: n,
            start_date_ist: start,
            max_installments: None,
            contribution_end_date: None,
            rebalance_after_sip: false,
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

// ---- gap 0014: sizing, extended cadences, caps ----

#[test]
fn new_cadence_date_sequences() {
    let w = CashFlowSchedule::try_new(parts(
        ContributionCadence::EveryNWeeks { weeks: 3 },
        3,
        d(2026, 12, 1),
    ))
    .unwrap();
    assert_eq!(
        w.scheduled_dates().unwrap(),
        vec![d(2026, 12, 1), d(2026, 12, 22), d(2027, 1, 12)]
    );
    let n = CashFlowSchedule::try_new(parts(
        ContributionCadence::EveryNDays { days: 10 },
        3,
        d(2026, 2, 25),
    ))
    .unwrap();
    assert_eq!(
        n.scheduled_dates().unwrap(),
        vec![d(2026, 2, 25), d(2026, 3, 7), d(2026, 3, 17)]
    );
    // day >= start day: first date this month; then +2 months each.
    let m = CashFlowSchedule::try_new(parts(
        ContributionCadence::EveryNMonths { months: 2, day: 28 },
        3,
        d(2026, 12, 31),
    ))
    .unwrap();
    // start day 31 > 28 => first date is 28th of next month.
    assert_eq!(
        m.scheduled_dates().unwrap(),
        vec![d(2027, 1, 28), d(2027, 3, 28), d(2027, 5, 28)]
    );
    let m2 = CashFlowSchedule::try_new(parts(
        ContributionCadence::EveryNMonths { months: 2, day: 15 },
        2,
        d(2026, 12, 10),
    ))
    .unwrap();
    assert_eq!(
        m2.scheduled_dates().unwrap(),
        vec![d(2026, 12, 15), d(2027, 2, 15)]
    );
}

#[test]
fn new_cadence_validation() {
    for c in [
        ContributionCadence::EveryNWeeks { weeks: 0 },
        ContributionCadence::EveryNMonths { months: 0, day: 1 },
        ContributionCadence::EveryNMonths { months: 1, day: 29 },
        ContributionCadence::EveryNMonths { months: 1, day: 0 },
        ContributionCadence::EveryNDays { days: 0 },
    ] {
        assert!(c.validate().is_err(), "{c:?}");
        let mut p = parts(ContributionCadence::Weekly, 2, d(2026, 12, 1));
        p.cadence = c;
        assert!(CashFlowSchedule::try_new(p).is_err());
    }
    for js in [
        r#"{"kind":"every_n_weeks","weeks":0}"#,
        r#"{"kind":"every_n_months","months":2,"day":29}"#,
        r#"{"kind":"every_n_days","days":0}"#,
    ] {
        assert!(
            serde_json::from_str::<ContributionCadence>(js).is_err(),
            "{js}"
        );
    }
    let ok: ContributionCadence =
        serde_json::from_str(r#"{"kind":"every_n_months","months":2,"day":5}"#).unwrap();
    assert_eq!(ok, ContributionCadence::EveryNMonths { months: 2, day: 5 });
}

#[test]
fn sizing_validation() {
    let mut p = lot_parts(ContributionCadence::Weekly, 3, d(2026, 12, 1), 2);
    p.periodic_amount = Some(inr(1_000));
    assert!(
        CashFlowSchedule::try_new(p).is_err(),
        "lots + fixed conflict"
    );
    let mut p = parts(ContributionCadence::Weekly, 3, d(2026, 12, 1));
    p.periodic_amount = None;
    assert!(CashFlowSchedule::try_new(p).is_err(), "neither given");
    let mut p = parts(ContributionCadence::Weekly, 3, d(2026, 12, 1));
    p.contribution_end_date = Some(d(2026, 11, 30));
    assert!(CashFlowSchedule::try_new(p).is_err(), "end < start");
    let mut p = parts(ContributionCadence::Weekly, 3, d(2026, 12, 1));
    p.max_installments = Some(0);
    assert!(CashFlowSchedule::try_new(p).is_err(), "max 0");
    // lots == 0 is a valid cashless rebalance.
    let s = CashFlowSchedule::try_new(lot_parts(ContributionCadence::Weekly, 3, d(2026, 12, 1), 0))
        .unwrap();
    assert_eq!(s.sizing(), ContributionSizing::BasketLots { lots: 0 });
    assert_eq!(s.periodic_amount(), None);
    let legacy =
        CashFlowSchedule::try_new(parts(ContributionCadence::Weekly, 3, d(2026, 12, 1))).unwrap();
    assert_eq!(
        legacy.sizing(),
        ContributionSizing::FixedAmount {
            amount: inr(10_000)
        }
    );
}

#[test]
fn caps_with_and_without_rebalance() {
    let mut p = parts(ContributionCadence::Weekly, 10, d(2026, 12, 1));
    p.max_installments = Some(3);
    let trunc = CashFlowSchedule::try_new(p.clone()).unwrap();
    assert_eq!(trunc.cash_injecting_installments().unwrap(), 3);
    assert_eq!(trunc.expand_dates(&cal()).unwrap().len(), 3);
    let ev = trunc.expand(&cal()).unwrap();
    assert_eq!(ev.len(), 4); // initial + 3
    assert_eq!(
        trunc.total_contributed().unwrap().amount(),
        Decimal::from(80_000)
    );

    p.rebalance_after_sip = true;
    let reb = CashFlowSchedule::try_new(p).unwrap();
    assert_eq!(reb.expand_dates(&cal()).unwrap().len(), 10);
    assert_eq!(reb.expand(&cal()).unwrap().len(), 4);
    assert_eq!(reb.cash_injecting_installments().unwrap(), 3);
    assert_eq!(
        reb.total_contributed().unwrap().amount(),
        Decimal::from(80_000)
    );
}

#[test]
fn contribution_end_date_caps_cash() {
    let mut p = parts(ContributionCadence::Weekly, 10, d(2026, 12, 1));
    p.contribution_end_date = Some(d(2026, 12, 15));
    let s = CashFlowSchedule::try_new(p).unwrap();
    assert_eq!(s.cash_injecting_installments().unwrap(), 3);
}

#[test]
fn basket_lots_expansion() {
    let s = CashFlowSchedule::try_new(lot_parts(ContributionCadence::Weekly, 3, d(2026, 12, 1), 4))
        .unwrap();
    assert!(s.expand(&cal()).is_err());
    assert!(s.total_contributed().is_err());
    let ev = s.expand_lots(&cal(), inr(2_500)).unwrap();
    assert_eq!(ev.len(), 4);
    assert_eq!(ev[1].amount, inr(10_000));
    assert!(
        s.expand_lots(&cal(), Money::new(Decimal::from(5), Currency::Usd))
            .is_err()
    );
    let z = CashFlowSchedule::try_new(lot_parts(ContributionCadence::Weekly, 3, d(2026, 12, 1), 0))
        .unwrap();
    let ev = z.expand_lots(&cal(), inr(2_500)).unwrap();
    assert_eq!(ev.len(), 1); // initial only
    assert_eq!(ev[0].kind, CashFlowKind::Initial);
    // fixed schedules reject expand_lots
    let f =
        CashFlowSchedule::try_new(parts(ContributionCadence::Weekly, 2, d(2026, 12, 1))).unwrap();
    assert!(f.expand_lots(&cal(), inr(1)).is_err());
}

#[test]
fn golden_lot_sip_round_trip_and_legacy_unchanged() {
    let raw = include_str!("golden/cashflow_lot_sip.json");
    let v: serde_json::Value = serde_json::from_str(raw).unwrap();
    let s: CashFlowSchedule = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(s).unwrap(), v);
    // legacy payload: no new keys appear on re-serialize
    let legacy: CashFlowSchedule = serde_json::from_value(json()).unwrap();
    let out = serde_json::to_value(legacy).unwrap();
    for k in [
        "sizing",
        "max_installments",
        "contribution_end_date",
        "rebalance_after_sip",
    ] {
        assert!(out.get(k).is_none(), "{k}");
    }
    // both periodic_amount and sizing => rejected
    let mut bad = v;
    bad["periodic_amount"] = serde_json::json!({"amount": "1", "currency": "Inr"});
    assert!(serde_json::from_value::<CashFlowSchedule>(bad).is_err());
}

proptest! {
    #[test]
    fn cadence_dates_strictly_increasing_and_caps(
        cadence in cadence_strategy(),
        n in 1u16..=60,
        offset in 0i64..3650,
        cap in proptest::option::of(1u32..80),
    ) {
        let start = d(2024, 1, 1) + chrono::Duration::days(offset);
        let mut p = parts(cadence, n, start);
        p.max_installments = cap;
        let s = CashFlowSchedule::try_new(p).unwrap();
        let raw = s.scheduled_dates().unwrap();
        prop_assert_eq!(raw.len(), usize::from(n));
        prop_assert!(raw.windows(2).all(|w| w[0] < w[1]));
        let k = s.cash_injecting_installments().unwrap();
        prop_assert!(k <= u32::from(n));
        if let Some(c) = cap { prop_assert!(k <= c); }
    }
}
