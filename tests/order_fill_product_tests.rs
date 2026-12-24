//! Schema v23 (plan 0009): orders and fills carry their product.

use std::fs;

use chrono::{TimeZone, Utc};
use tantra_core::*;

const ALL: [Product; 6] = [
    Product::Delivery,
    Product::Intraday,
    Product::Normal,
    Product::Mtf,
    Product::CoverOrder,
    Product::BracketOrder,
];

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

fn fill() -> FillReport {
    FillReport::new(
        "F-1",
        "B-1",
        uuid::Uuid::from_u128(1),
        InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        OrderSide::Buy,
        Price::from_rupees("100").unwrap(),
        Quantity::from_u64(40),
        "ALGO-1",
        Utc.with_ymd_and_hms(2026, 1, 2, 9, 15, 0).unwrap(),
        "default",
    )
}

#[test]
fn new_defaults_to_delivery() {
    assert_eq!(order().product, Product::Delivery);
    assert_eq!(fill().product, Product::Delivery);
}

#[test]
fn with_product_sets_it() {
    assert_eq!(order().with_product(Product::Mtf).product, Product::Mtf);
    assert_eq!(
        fill().with_product(Product::Normal).product,
        Product::Normal
    );
}

#[test]
fn v22_payloads_without_product_read_as_delivery() {
    let mut o = serde_json::to_value(order()).unwrap();
    o.as_object_mut().unwrap().remove("product");
    let o: OrderRequest = serde_json::from_value(o).unwrap();
    assert_eq!(o.product, Product::Delivery);

    let mut f = serde_json::to_value(fill()).unwrap();
    f.as_object_mut().unwrap().remove("product");
    let f: FillReport = serde_json::from_value(f).unwrap();
    assert_eq!(f.product, Product::Delivery);
}

#[test]
fn every_product_round_trips() {
    for p in ALL {
        let o = order().with_product(p);
        let back: OrderRequest = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        assert_eq!(back, o);
        assert_eq!(back.product, p);
        let f = fill().with_product(p);
        let back: FillReport = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
        assert_eq!(back, f);
        assert_eq!(back.product, p);
    }
}

#[test]
fn golden_order_request_v23() {
    let json = fs::read_to_string("schema/golden/order_request_v23.json").unwrap();
    let o: OrderRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(o.product, Product::Intraday);
    assert_eq!(o.instrument.symbol(), "RELIANCE");
    let again: OrderRequest = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
    assert_eq!(again, o);
}

#[test]
fn golden_fill_report_v23() {
    let json = fs::read_to_string("schema/golden/fill_report_v23.json").unwrap();
    let f: FillReport = serde_json::from_str(&json).unwrap();
    assert_eq!(f.product, Product::Mtf);
    assert_eq!(f.fill_id, "B-1:40");
    let again: FillReport = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
    assert_eq!(again, f);
}
