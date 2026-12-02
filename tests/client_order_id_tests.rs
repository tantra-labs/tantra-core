//! `ClientOrderId` is UUID-backed; the wire format stays a plain UUID string.

use chrono::{TimeZone, Utc};
use serde_json::{Value, json};
use std::str::FromStr;
use tantra_core::*;
use uuid::Uuid;

const UUID_STR: &str = "00000000-0000-0000-0000-00000000002a";

fn uuid() -> Uuid {
    Uuid::from_u128(42)
}

fn instrument() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

#[test]
fn client_order_id_serializes_as_uuid_string() {
    let id = ClientOrderId::new(uuid());
    assert_eq!(serde_json::to_value(id).unwrap(), json!(UUID_STR));
    assert_eq!(id.to_string(), UUID_STR);
    let back: ClientOrderId = serde_json::from_value(json!(UUID_STR)).unwrap();
    assert_eq!(back, id);
    assert_eq!(id, uuid());
    assert_eq!(uuid(), id);
}

#[test]
fn client_order_id_rejects_non_uuid() {
    assert!(serde_json::from_value::<ClientOrderId>(json!("CO-42")).is_err());
    assert!(matches!(
        ClientOrderId::from_str("CO-42"),
        Err(CoreError::InvalidClientOrderId(_))
    ));
    assert_eq!(ClientOrderId::from_str(UUID_STR).unwrap().as_uuid(), uuid());
}

#[test]
fn algo_id_serializes_as_plain_string() {
    let a = AlgoId::new("algo-1");
    assert_eq!(serde_json::to_value(&a).unwrap(), json!("algo-1"));
    assert!(a == "algo-1");
    assert!(a == *"algo-1");
    let owned = "algo-1".to_string();
    assert!(a == owned);
    assert!(!a.is_empty());
}

#[test]
fn order_request_wire_shape_and_correlation() {
    let req = OrderRequest::with_id(
        uuid(),
        instrument(),
        OrderSide::Buy,
        OrderType::Market,
        Quantity::from_u64(1),
        "algo-1",
    );
    assert_eq!(req.correlation_id, Some(uuid()));
    let v: Value = serde_json::to_value(&req).unwrap();
    assert_eq!(v["client_order_id"], json!(UUID_STR));
    assert_eq!(v["algo_id"], json!("algo-1"));
    assert_eq!(v["correlation_id"], json!(UUID_STR));
    let back: OrderRequest = serde_json::from_value(v).unwrap();
    assert_eq!(back, req);
}

#[test]
fn ack_and_fill_wire_shape() {
    let ts = Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap();
    let ack = OrderAck::new("O-1", uuid(), OrderStatus::New, ts);
    let v = serde_json::to_value(&ack).unwrap();
    assert_eq!(v["client_order_id"], json!(UUID_STR));
    assert_eq!(serde_json::from_value::<OrderAck>(v).unwrap(), ack);

    let fill = FillReport::new(
        "F-1",
        "O-1",
        uuid(),
        instrument(),
        OrderSide::Buy,
        Price::from_rupees("100.00").unwrap(),
        Quantity::from_u64(1),
        "algo-1",
        ts,
        "default",
    );
    let v = serde_json::to_value(&fill).unwrap();
    assert_eq!(v["client_order_id"], json!(UUID_STR));
    assert_eq!(v["algo_id"], json!("algo-1"));
    assert_eq!(serde_json::from_value::<FillReport>(v).unwrap(), fill);
}
