use rust_decimal::Decimal;
use tantra_core::*;

fn inr(n: i64) -> Money {
    Money::inr(Decimal::new(n, 0))
}

#[test]
fn old_json_without_dp_charges_parses_to_zero() {
    let z = FeeBreakdown::zero(Currency::Inr);
    let mut v = serde_json::to_value(z).unwrap();
    v.as_object_mut().unwrap().remove("dp_charges");
    let parsed: FeeBreakdown = serde_json::from_value(v).unwrap();
    assert_eq!(parsed.dp_charges, Money::inr(Decimal::ZERO));
}

#[test]
fn total_includes_dp_charges() {
    let mut f = FeeBreakdown::zero(Currency::Inr);
    f.brokerage = inr(1);
    f.dp_charges = inr(15);
    assert_eq!(f.total().unwrap(), inr(16));
}

#[test]
fn checked_add_sums_dp_charges() {
    let mut a = FeeBreakdown::zero(Currency::Inr);
    a.dp_charges = inr(15);
    let mut b = FeeBreakdown::zero(Currency::Inr);
    b.dp_charges = inr(3);
    assert_eq!(a.checked_add(&b).unwrap().dp_charges, inr(18));
}
