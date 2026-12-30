//! Modify/cancel variety routing and TimeInForce::Ttl (core gap 0024).
use rust_decimal::Decimal;
use tantra_core::*;

fn inst() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}
fn qty(n: i64) -> Quantity {
    Quantity::try_new(Decimal::from(n)).unwrap()
}
fn base() -> ModifyRequest {
    let mut m = ModifyRequest::new(inst(), AlgoId::new("algo-1"));
    m.order_id = Some(VenueOrderId("V1".into()));
    m.new_qty = Some(qty(10));
    m
}

#[test]
fn modify_happy() {
    assert!(base().validate().is_ok());
}

#[test]
fn modify_negatives() {
    let mut m = base();
    m.order_id = None;
    assert!(m.validate().is_err());
    let mut m = base();
    m.new_qty = None;
    assert!(m.validate().is_err());
    let mut m = base();
    m.algo_id = AlgoId::new("");
    assert!(m.validate().is_err());
    let mut m = base();
    m.new_qty = Some(qty(0));
    assert!(m.validate().is_err());
    let mut m = base();
    m.new_disclosed_qty = Some(qty(11));
    assert!(m.validate().is_err());
    let mut m = base();
    m.new_disclosed_qty = Some(qty(5));
    assert!(m.validate().is_ok());
}

#[test]
fn cancel_validate() {
    let mut c = CancelRequest {
        instrument: inst(),
        order_id: None,
        client_order_id: None,
        variety: Some(OrderVariety::Cover),
        leg: Some(OrderLeg::StopLoss),
        algo_id: None,
        client_id: None,
    };
    assert!(c.validate().is_err());
    c.order_id = Some(VenueOrderId("V1".into()));
    assert!(c.validate().is_ok());
}

#[test]
fn v24_payloads_deserialize() {
    let inst_json = serde_json::to_value(inst()).unwrap();
    let m: ModifyRequest = serde_json::from_value(serde_json::json!({
        "instrument": inst_json, "new_qty": "5", "new_price": "100.5",
        "algo_id": "a1", "client_id": "c"
    }))
    .unwrap();
    assert!(m.order_id.is_none() && m.new_qty.is_some());
    let c: CancelRequest = serde_json::from_value(serde_json::json!({
        "instrument": inst_json,
        "client_order_id": "6ba7b810-9dad-11d1-80b4-00c04fd430c8",
        "algo_id": "a1"
    }))
    .unwrap();
    assert!(c.client_order_id.is_some() && c.validate().is_ok());
}

#[test]
fn tif_wire_and_ttl() {
    assert_eq!(serde_json::to_string(&TimeInForce::Day).unwrap(), "\"DAY\"");
    assert_eq!(serde_json::to_string(&TimeInForce::Ioc).unwrap(), "\"IOC\"");
    assert_eq!(serde_json::to_string(&TimeInForce::Gtc).unwrap(), "\"GTC\"");
    let t = TimeInForce::ttl(30).unwrap();
    let j = serde_json::to_string(&t).unwrap();
    assert_eq!(serde_json::from_str::<TimeInForce>(&j).unwrap(), t);
    assert!(TimeInForce::ttl(0).is_err());
    assert!(TimeInForce::ttl(1441).is_err());
    assert!(TimeInForce::ttl(1).is_ok() && TimeInForce::ttl(1440).is_ok());
}
