//! Bar invariants, interval and validating deserialization (gap 0009 items 1-3).

use chrono::{DateTime, Utc};
use proptest::prelude::*;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use tantra_core::*;

fn inst() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

fn ts() -> DateTime<Utc> {
    "2026-01-05T03:45:00Z".parse().unwrap()
}

fn px(s: &str) -> Price {
    Price::from_rupees(s).unwrap()
}

fn mk(o: &str, h: &str, l: &str, c: &str) -> Result<Bar, CoreError> {
    Bar::try_new(
        inst(),
        Timeframe::M5,
        px(o),
        px(h),
        px(l),
        px(c),
        Quantity::from_u64(1),
        ts(),
    )
}

fn golden() -> Value {
    serde_json::from_str(include_str!("golden/bar.json")).unwrap()
}

#[test]
fn golden_round_trip() {
    let g = golden();
    for v in g["valid"].as_array().unwrap() {
        let bar: Bar = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(bar.interval, Timeframe::M5);
        assert_eq!(serde_json::to_value(&bar).unwrap(), *v);
        let again: Bar = serde_json::from_str(&serde_json::to_string(&bar).unwrap()).unwrap();
        assert_eq!(again, bar);
    }
}

#[test]
fn golden_invalid_rejected_via_serde() {
    let g = golden();
    for (name, body) in g["invalid"].as_object().unwrap() {
        let mut v = body.clone();
        let o = v.as_object_mut().unwrap();
        o.insert("instrument".into(), serde_json::to_value(inst()).unwrap());
        o.insert("interval".into(), json!("m5"));
        o.insert("timestamp".into(), json!("2026-01-05T03:45:00Z"));
        assert!(
            serde_json::from_value::<Bar>(v).is_err(),
            "{name} should be rejected"
        );
    }
}

#[test]
fn interval_is_required() {
    let mut v = golden()["valid"][0].clone();
    v.as_object_mut().unwrap().remove("interval");
    assert!(serde_json::from_value::<Bar>(v).is_err());
}

#[test]
fn try_new_accepts_valid() {
    assert!(mk("10", "12", "9", "11").is_ok());
    assert!(mk("10", "10", "10", "10").is_ok());
}

#[test]
fn try_new_rejects_high_below_open_or_close() {
    assert!(matches!(
        mk("10", "9", "8", "8"),
        Err(CoreError::InvalidBar(_))
    ));
    assert!(matches!(
        mk("8", "9", "8", "10"),
        Err(CoreError::InvalidBar(_))
    ));
}

#[test]
fn try_new_rejects_low_above_open_or_close() {
    assert!(matches!(
        mk("10", "12", "11", "12"),
        Err(CoreError::InvalidBar(_))
    ));
    assert!(matches!(
        mk("12", "12", "11", "10"),
        Err(CoreError::InvalidBar(_))
    ));
}

#[test]
fn try_new_rejects_high_below_low() {
    assert!(matches!(
        mk("15", "10", "20", "15"),
        Err(CoreError::InvalidBar(_))
    ));
}

#[test]
fn negative_volume_unrepresentable() {
    assert!(Quantity::try_new(Decimal::new(-1, 0)).is_err());
}

proptest! {
    #[test]
    fn try_new_iff_ordering(o in 0i64..10_000, h in 0i64..10_000, l in 0i64..10_000, c in 0i64..10_000) {
        let p = |cents: i64| Price::try_new(Decimal::new(cents, 2)).unwrap();
        let r = Bar::try_new(inst(), Timeframe::D1, p(o), p(h), p(l), p(c), Quantity::ZERO, ts());
        let ok = h >= o.max(c) && l <= o.min(c) && h >= l;
        prop_assert_eq!(r.is_ok(), ok);
        if let Ok(bar) = r {
            let back: Bar = serde_json::from_str(&serde_json::to_string(&bar).unwrap()).unwrap();
            prop_assert_eq!(back, bar);
        }
    }
}
