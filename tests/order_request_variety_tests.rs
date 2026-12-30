//! Schema v26 (gap 0024): `OrderRequest` carries variety and disclosed quantity.

use tantra_core::*;

fn order() -> OrderRequest {
    OrderRequest::with_id(
        uuid::Uuid::from_u128(1),
        InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        OrderSide::Buy,
        OrderType::Market,
        Quantity::from_u64(100),
        "ALGO-1",
    )
}

#[test]
fn v25_payload_reads_as_regular_without_disclosed() {
    let mut v = serde_json::to_value(order()).unwrap();
    let obj = v.as_object_mut().unwrap();
    obj.remove("variety");
    obj.remove("disclosed_quantity");
    let back: OrderRequest = serde_json::from_value(v).unwrap();
    assert_eq!(back.variety, OrderVariety::Regular);
    assert_eq!(back.disclosed_quantity, None);
}

#[test]
fn iceberg_round_trips() {
    let mut o = order();
    o.variety = OrderVariety::Iceberg;
    o.disclosed_quantity = Some(Quantity::from_u64(10));
    let json = serde_json::to_string(&o).unwrap();
    assert!(json.contains("\"variety\":\"iceberg\""));
    let back: OrderRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(back, o);
}

#[test]
fn validate_disclosed_rules() {
    let mut o = order();
    assert!(o.validate_disclosed().is_ok());
    o.disclosed_quantity = Some(Quantity::from_u64(0));
    assert!(o.validate_disclosed().is_err());
    o.disclosed_quantity = Some(Quantity::from_u64(101));
    assert!(o.validate_disclosed().is_err());
    o.disclosed_quantity = Some(Quantity::from_u64(100));
    assert!(o.validate_disclosed().is_ok());
    o.disclosed_quantity = Some(Quantity::from_u64(1));
    assert!(o.validate_disclosed().is_ok());
}
