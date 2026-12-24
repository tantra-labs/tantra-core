//! Schema v22 (plan 0008): TaxLot cost basis, PlaceOrder instrument, AlgoId-typed
//! decisions, FeeEstimateRequest commodity class.

use std::fs;

use chrono::{NaiveDate, TimeZone, Utc};
use proptest::prelude::*;
use rust_decimal::Decimal;
use tantra_core::*;

fn lot(price: Decimal, qty: Decimal, basis: Money) -> TaxLot {
    TaxLot {
        lot_id: LotId::new("L1"),
        account_id: AccountId::new("A1"),
        instrument: InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        side: PositionSide::Long,
        entry_price: Price::try_new(price).unwrap(),
        quantity: Quantity::try_new(qty).unwrap(),
        remaining_quantity: Quantity::try_new(qty).unwrap(),
        entry_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        cost_basis: basis,
    }
}

#[test]
fn taxlot_round_trip() {
    let l = lot(
        Decimal::from(100),
        Decimal::from(7),
        Money::inr(Decimal::new(70001, 2)),
    );
    let json = serde_json::to_string(&l).unwrap();
    assert_eq!(serde_json::from_str::<TaxLot>(&json).unwrap(), l);
}

#[test]
fn taxlot_legacy_json_defaults_cost_basis() {
    let l = lot(
        Decimal::new(25050, 2),
        Decimal::from(10),
        Money::zero(Currency::Inr),
    );
    let mut v = serde_json::to_value(&l).unwrap();
    v.as_object_mut().unwrap().remove("cost_basis");
    let back: TaxLot = serde_json::from_value(v).unwrap();
    assert_eq!(
        back.cost_basis,
        Money::notional(back.entry_price, back.quantity, Currency::Inr)
    );
}

#[test]
fn taxlot_legacy_json_with_overflowing_basis_is_an_error() {
    let l = lot(Decimal::MAX, Decimal::from(10), Money::zero(Currency::Inr));
    let mut v = serde_json::to_value(&l).unwrap();
    v.as_object_mut().unwrap().remove("cost_basis");
    let err = serde_json::from_value::<TaxLot>(v).unwrap_err();
    assert!(err.to_string().contains("overflows"), "{err}");
}

#[test]
fn taxlot_basis_edges_and_currency_mismatch() {
    let l = lot(
        Decimal::from(100),
        Decimal::from(3),
        Money::inr(Decimal::from(100)),
    );
    assert_eq!(l.basis_of(l.quantity).unwrap(), l.cost_basis);
    assert_eq!(
        l.basis_of(Quantity::try_new(Decimal::ZERO).unwrap())
            .unwrap(),
        Money::zero(Currency::Inr)
    );
    assert!(
        l.basis_of(Quantity::try_new(Decimal::from(4)).unwrap())
            .is_err()
    );
    assert!(
        l.matched_basis(Quantity::try_new(Decimal::from(4)).unwrap())
            .is_err()
    );
    assert!(
        l.matched_basis(Quantity::try_new(Decimal::ZERO).unwrap())
            .is_err()
    );
    assert!(
        Money::inr(Decimal::ONE)
            .checked_sub(Money::zero(Currency::Usd))
            .is_err()
    );
}

proptest! {
    #[test]
    fn matched_basis_sums_to_cost_basis(
        paise in 1i64..10_000_000_000,
        qty in 1u32..500,
        cuts in proptest::collection::vec(1u32..50, 1..30),
    ) {
        let basis = Money::inr(Decimal::new(paise, 2));
        let mut l = lot(Decimal::ONE, Decimal::from(qty), basis);
        let mut sum = Money::zero(Currency::Inr);
        let mut remaining = qty;
        for c in cuts.iter().copied().chain(std::iter::once(u32::MAX)) {
            if remaining == 0 { break; }
            let m = c.min(remaining);
            let mq = Quantity::try_new(Decimal::from(m)).unwrap();
            sum = sum.checked_add(l.matched_basis(mq).unwrap()).unwrap();
            remaining -= m;
            l.remaining_quantity = Quantity::try_new(Decimal::from(remaining)).unwrap();
        }
        prop_assert_eq!(sum, basis);
        prop_assert_eq!(l.remaining_basis().unwrap(), Money::zero(Currency::Inr));
    }
}

fn parse(json: &str) -> Result<Decision, serde_json::Error> {
    serde_json::from_str(json)
}

fn rel() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

const TAIL: &str = r#""side":"BUY","qty":"1","algo_id":"algo-1234""#;

fn place(head: &str) -> String {
    format!(r#"{{"action":"place_order",{head},{TAIL}}}"#)
}

fn instrument_of(d: Decision) -> InstrumentId {
    match d {
        Decision::PlaceOrder { instrument, .. } => instrument,
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn place_order_instrument_forms() {
    let obj = place(r#""instrument":{"exchange":"NSE","symbol":"RELIANCE"}"#);
    assert_eq!(instrument_of(parse(&obj).unwrap()), rel());
    let q = place(r#""instrument":"NSE:RELIANCE""#);
    assert_eq!(instrument_of(parse(&q).unwrap()), rel());
    let legacy = place(r#""symbol":"RELIANCE""#);
    assert_eq!(instrument_of(parse(&legacy).unwrap()), rel());
    let legacy_q = place(r#""symbol":"BSE:RELIANCE""#);
    assert_eq!(
        instrument_of(parse(&legacy_q).unwrap()),
        InstrumentId::try_new(Exchange::Bse, "RELIANCE").unwrap()
    );
}

#[test]
fn place_order_instrument_rejections() {
    let bare = place(r#""instrument":"RELIANCE""#);
    let err = parse(&bare).unwrap_err().to_string();
    assert!(err.contains("EXCHANGE:SYMBOL"), "{err}");
    let both = place(r#""instrument":"NSE:RELIANCE","symbol":"RELIANCE""#);
    assert!(parse(&both).is_err());
    let neither = format!(r#"{{"action":"place_order",{TAIL}}}"#);
    assert!(parse(&neither).is_err());
    let unknown = place(r#""symbol":"RELIANCE","bogus":1"#);
    assert!(parse(&unknown).is_err());
}

#[test]
fn bad_algo_ids_rejected() {
    let bad = r#"{"action":"place_order","symbol":"TCS","side":"BUY","qty":"1","algo_id":"ab"}"#;
    assert!(parse(bad).is_err());
    assert!(parse(r#"{"action":"cancel_all","algo_id":"ab"}"#).is_err());
    assert!(parse(r#"{"action":"cancel_all","algo_id":"abcd"}"#).is_ok());
}

#[test]
fn place_order_serialises_instrument_not_symbol() {
    let d = parse(&place(r#""symbol":"RELIANCE""#)).unwrap();
    let v = serde_json::to_value(&d).unwrap();
    assert!(v.get("symbol").is_none());
    assert_eq!(v["instrument"]["symbol"], "RELIANCE");
    assert_eq!(serde_json::from_value::<Decision>(v).unwrap(), d);
}

#[test]
fn legacy_golden_equals_new_golden() {
    let new = fs::read_to_string("schema/golden/decision_placeorder_golden.json").unwrap();
    let old = fs::read_to_string("schema/golden/decision_placeorder_legacy_symbol.json").unwrap();
    assert_eq!(parse(&new).unwrap(), parse(&old).unwrap());
}

fn fee_req_json(extra: &str) -> String {
    let mut v = serde_json::to_value(FeeEstimateRequest {
        instrument: rel(),
        instrument_kind: InstrumentKind::Equity,
        side: OrderSide::Buy,
        price: Price::try_new(Decimal::from(10)).unwrap(),
        quantity: Quantity::try_new(Decimal::from(1)).unwrap(),
        product: FeeProduct::Delivery,
        commodity_class: None,
    })
    .unwrap();
    if !extra.is_empty() {
        v["commodity_class"] = serde_json::json!(extra);
    }
    v.to_string()
}

#[test]
fn fee_request_commodity_class() {
    let none: FeeEstimateRequest = serde_json::from_str(&fee_req_json("")).unwrap();
    assert_eq!(none.commodity_class, None);
    assert!(
        !serde_json::to_string(&none)
            .unwrap()
            .contains("commodity_class")
    );
    let agri: FeeEstimateRequest = serde_json::from_str(&fee_req_json("agri")).unwrap();
    assert_eq!(agri.commodity_class, Some(CommodityClass::Agri));
    let back = serde_json::to_string(&agri).unwrap();
    assert_eq!(
        serde_json::from_str::<FeeEstimateRequest>(&back).unwrap(),
        agri
    );
    assert_eq!(CommodityClass::default(), CommodityClass::NonAgri);
}
