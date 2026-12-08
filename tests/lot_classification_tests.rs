use tantra_core::{DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS, LotClassification, LotId, Product};

#[test]
fn golden_round_trip() {
    let raw = include_str!("golden/lot_classification.json");
    let parsed: LotClassification = serde_json::from_str(raw).unwrap();
    assert_eq!(parsed, LotClassification::delivery_equity(LotId::new("L1")));
    let expected: serde_json::Value = serde_json::from_str(raw).unwrap();
    assert_eq!(serde_json::to_value(&parsed).unwrap(), expected);
}

#[test]
fn rejects_unknown_fields() {
    let raw = r#"{"lot_id":"L1","product":"delivery","holding_threshold_days":365,"extra":1}"#;
    assert!(serde_json::from_str::<LotClassification>(raw).is_err());
}

#[test]
fn long_term_boundary() {
    let c = LotClassification::delivery_equity(LotId::new("L1"));
    assert!(!c.is_long_term(365));
    assert!(c.is_long_term(366));
    assert!(!c.is_long_term(-1));
    assert!(!c.is_long_term(0));
}

#[test]
fn none_threshold_never_long_term() {
    let c = LotClassification {
        lot_id: LotId::new("L2"),
        product: Product::Intraday,
        holding_threshold_days: None,
    };
    assert!(!c.is_long_term(100_000));
    assert!(!c.is_long_term(-5));
    let json = serde_json::to_value(&c).unwrap();
    assert!(json["holding_threshold_days"].is_null());
}

#[test]
fn delivery_equity_defaults() {
    let c = LotClassification::delivery_equity(LotId::new("L3"));
    assert_eq!(c.product, Product::Delivery);
    assert_eq!(
        c.holding_threshold_days,
        Some(DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS)
    );
    assert_eq!(DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS, 365);
}
