//! Golden, edge-case and property tests for `tantra_core::sortino_ratio`.

use proptest::prelude::*;
use rust_decimal::Decimal;
use serde::Deserialize;
use tantra_core::{QuantError, QuantSeries, sortino_ratio};

fn d(s: &str) -> Decimal {
    s.parse().unwrap()
}

#[derive(Deserialize)]
struct Vector {
    returns: Vec<String>,
    target: String,
    factor: String,
    expected: String,
}

#[test]
fn golden_vectors_match_to_8dp() {
    let raw = include_str!("golden/sortino_vectors.json");
    let vectors: Vec<Vector> = serde_json::from_str(raw).unwrap();
    assert!(!vectors.is_empty());
    for v in vectors {
        let series: QuantSeries = v.returns.iter().map(|s| d(s)).collect::<Vec<_>>().into();
        let got = sortino_ratio(&series, d(&v.target), d(&v.factor)).unwrap();
        assert_eq!(got.round_dp(8), d(&v.expected), "returns {:?}", v.returns);
    }
}

#[test]
fn hand_computed_vector() {
    let series: QuantSeries = vec![d("0.02"), d("-0.01"), d("0.03"), d("-0.02")].into();
    let got = sortino_ratio(&series, Decimal::ZERO, d("4")).unwrap();
    assert_eq!(got.round_dp(8), d("0.89442719"));
}

#[test]
fn constant_above_target_is_division_by_zero() {
    let series: QuantSeries = vec![d("0.01"), d("0.01"), d("0.01")].into();
    assert_eq!(
        sortino_ratio(&series, Decimal::ZERO, d("252")),
        Err(QuantError::DivisionByZero)
    );
}

#[test]
fn insufficient_data() {
    let series: QuantSeries = vec![d("0.01")].into();
    assert_eq!(
        sortino_ratio(&series, Decimal::ZERO, d("252")),
        Err(QuantError::InsufficientData { needed: 2, got: 1 })
    );
}

#[test]
fn negative_factor_is_invalid() {
    let series: QuantSeries = vec![d("0.01"), d("-0.01")].into();
    assert!(matches!(
        sortino_ratio(&series, Decimal::ZERO, d("-1")),
        Err(QuantError::InvalidArgument(_))
    ));
}

proptest! {
    #[test]
    fn scaling_returns_and_target_preserves_ratio_sign(
        raw in proptest::collection::vec(-500i64..500, 3..20),
        k in 2i64..10,
    ) {
        let base: Vec<Decimal> = raw.iter().map(|x| Decimal::new(*x, 4)).collect();
        let scaled: Vec<Decimal> = base.iter().map(|x| *x * Decimal::from(k)).collect();
        let a = sortino_ratio(&base.into(), Decimal::ZERO, Decimal::from(252));
        let b = sortino_ratio(&scaled.into(), Decimal::ZERO, Decimal::from(252));
        match (a, b) {
            (Ok(x), Ok(y)) => {
                prop_assert_eq!(x.is_sign_negative() || x.is_zero(), y.is_sign_negative() || y.is_zero());
                prop_assert!((x - y).abs() <= Decimal::new(1, 6));
            }
            (Err(_), Err(_)) => {}
            (a, b) => prop_assert!(false, "mismatch {a:?} {b:?}"),
        }
    }
}
