//! Canonical `Product` taxonomy (workspace gap 0014).

use tantra_core::Product;

#[test]
fn serde_uses_snake_case() {
    assert_eq!(
        serde_json::to_string(&Product::Delivery).unwrap(),
        "\"delivery\""
    );
    assert_eq!(serde_json::to_string(&Product::Mtf).unwrap(), "\"mtf\"");
    assert_eq!(
        serde_json::to_string(&Product::CoverOrder).unwrap(),
        "\"cover_order\""
    );
}

#[test]
fn legacy_wire_names_still_deserialize() {
    for (legacy, want) in [
        ("cnc_delivery", Product::Delivery),
        ("mis_intraday", Product::Intraday),
        ("nrml_derivative", Product::Normal),
        ("mtf_margin", Product::Mtf),
        ("Delivery", Product::Delivery),
        ("Intraday", Product::Intraday),
        ("CoverOrder", Product::CoverOrder),
        ("BracketOrder", Product::BracketOrder),
    ] {
        let got: Product = serde_json::from_str(&format!("\"{legacy}\"")).unwrap();
        assert_eq!(got, want, "{legacy}");
    }
}

#[test]
fn settlement_and_carry_semantics() {
    assert!(Product::Delivery.requires_settlement());
    assert!(Product::Mtf.requires_settlement());
    for p in [
        Product::Intraday,
        Product::Normal,
        Product::CoverOrder,
        Product::BracketOrder,
    ] {
        assert!(!p.requires_settlement(), "{p:?}");
    }
    assert!(Product::Intraday.is_intraday());
    assert!(Product::CoverOrder.is_intraday());
    assert!(Product::BracketOrder.is_intraday());
    assert!(!Product::Delivery.is_intraday());
    assert!(!Product::Normal.is_intraday());
}
