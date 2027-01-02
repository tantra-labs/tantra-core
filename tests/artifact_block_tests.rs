//! Artifact block wire contract (gap 0026 item 3).

use proptest::prelude::*;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use tantra_core::{
    ArtifactBlock, ArtifactBlockKind, GridColumn, Metric, OrderBasketProposal, WeightingModelSpec,
};

fn round_trip(v: Value) -> ArtifactBlock {
    let b: ArtifactBlock = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&b).unwrap(), v);
    b
}

fn leg(sym: &str, side: &str, qty: &str) -> Value {
    json!({"instrument":{"exchange":"NSE","symbol":sym},"side":side,"quantity":qty,"order_type":{"type":"market"}})
}

fn grid(rows: Value, ty: &str) -> Value {
    json!({"kind":"data_grid","columns":[{"key":"a","label":"A","type":ty}],"rows":rows})
}

#[test]
fn round_trips_each_kind() {
    let b = round_trip(grid(json!([["1.50"], ["2"]]), "decimal"));
    assert_eq!(b.kind(), ArtifactBlockKind::DataGrid);
    let b = round_trip(
        json!({"kind":"chart_overlay","instrument":{"exchange":"NSE","symbol":"INFY"},"series":[{"name":"ma","points":[
        {"ts":"2026-01-01T00:00:00Z","value":"1.5"},{"ts":"2026-01-02T00:00:00Z","value":"1.6"}]}],
        "markers":[{"ts":"2026-01-01T00:00:00Z","price":"10.5","shape":"arrow_up","label":"buy"}]}),
    );
    assert_eq!(b.kind(), ArtifactBlockKind::ChartOverlay);
    let b = round_trip(
        json!({"kind":"metric_strip","metrics":[{"label":"CAGR","value":"12.5","format":"percent"}]}),
    );
    assert_eq!(b.kind(), ArtifactBlockKind::MetricStrip);
    let b = round_trip(
        json!({"kind":"action_proposal","basket":{"extension_id":"alloc.v1","title":"Rebalance",
        "legs":[leg("INFY","BUY","10"), leg("TCS","SELL","5")]}}),
    );
    assert_eq!(b.kind(), ArtifactBlockKind::ActionProposal);
}

#[test]
fn rejects_bad_grids() {
    let bad = |v: Value| assert!(serde_json::from_value::<ArtifactBlock>(v).is_err());
    bad(grid(json!([["1", "2"]]), "decimal"));
    bad(grid(json!([["abc"]]), "decimal"));
    bad(grid(json!([["1.5"]]), "integer"));
    bad(grid(json!([["2026-13-40"]]), "date"));
    bad(grid(json!([["nope"]]), "instrument"));
    round_trip(grid(json!([["NSE:INFY"]]), "instrument"));
    let mut v = grid(json!([]), "text");
    v["columns"] = json!([]);
    bad(v);
}

#[test]
fn rejects_non_increasing_series() {
    let v = json!({"kind":"chart_overlay","instrument":{"exchange":"NSE","symbol":"INFY"},"series":[{"name":"ma","points":[
        {"ts":"2026-01-02T00:00:00Z","value":"1"},{"ts":"2026-01-02T00:00:00Z","value":"2"}]}]});
    assert!(serde_json::from_value::<ArtifactBlock>(v).is_err());
    let empty = json!({"kind":"chart_overlay","instrument":{"exchange":"NSE","symbol":"INFY"}});
    assert!(serde_json::from_value::<ArtifactBlock>(empty).is_err());
}

fn basket(legs: Vec<Value>) -> Value {
    json!({"extension_id":"alloc.v1","title":"T","legs":legs})
}

#[test]
fn rejects_bad_baskets() {
    let bad = |legs: Vec<Value>| {
        assert!(serde_json::from_value::<OrderBasketProposal>(basket(legs)).is_err());
    };
    bad(vec![leg("INFY", "BUY", "0")]);
    bad(vec![leg("INFY", "BUY", "1"), leg("INFY", "BUY", "2")]);
    bad(vec![]);
    bad((0..201)
        .map(|i| leg(&format!("S{i}"), "BUY", "1"))
        .collect());
    let ok: Vec<Value> = (0..200)
        .map(|i| leg(&format!("S{i}"), "BUY", "1"))
        .collect();
    assert!(serde_json::from_value::<OrderBasketProposal>(basket(ok)).is_ok());
}

#[test]
fn weighting_extension_variant_round_trips() {
    let v = json!({"kind":"extension","extension_id":"alloc.v1"});
    let w: WeightingModelSpec = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&w).unwrap(), v);
    assert!(
        serde_json::from_value::<WeightingModelSpec>(
            json!({"kind":"extension","extension_id":"Bad Id"})
        )
        .is_err()
    );
}

fn parse_basket(legs: Vec<Value>) -> bool {
    serde_json::from_value::<OrderBasketProposal>(basket(legs)).is_ok()
}

#[test]
fn basket_dedupes_by_listing_identity() {
    let with_token = json!({"instrument":{"exchange":"NSE","symbol":"RELIANCE","token":"2885"},"side":"BUY","quantity":"1","order_type":{"type":"market"}});
    assert!(!parse_basket(vec![leg("RELIANCE", "BUY", "1"), with_token]));
    assert!(!parse_basket(vec![
        leg("RELIANCE", "BUY", "1"),
        leg("RELIANCE-EQ", "BUY", "1")
    ]));
    assert!(!parse_basket(vec![
        leg("RELIANCE", "BUY", "1"),
        leg("RELIANCE", "SELL", "1")
    ]));
}

#[test]
fn basket_readiness_and_extended_leg_round_trip() {
    let v = json!({
        "kind": "action_proposal",
        "basket": {
            "extension_id": "alloc.v1",
            "title": "Strategic Index Rebalance",
            "legs": [{
                "instrument": {"exchange": "NSE", "symbol": "INFY"},
                "side": "SELL",
                "quantity": "10",
                "order_type": {"type": "market"},
                "product": "delivery",
                "variety": "regular",
                "estimated_fee": "42.5",
                "churn_action": "exited_drop"
            }]
        },
        "sequence": "sell_first_cash_freeing",
        "readiness": {
            "net_cash_required": "200000",
            "available_broker_cash": "50000",
            "funding_delta": "150000",
            "broker_margin_required": "0",
            "hedge_margin_benefit": "0",
            "edis_required": true,
            "risk_precheck_passed": true,
            "approval_ticket_id": "ticket-001"
        }
    });
    let b = round_trip(v);
    if let ArtifactBlock::ActionProposal(p) = b {
        assert_eq!(
            p.sequence(),
            Some(tantra_core::BasketExecutionSequence::SellFirstCashFreeing)
        );
        let r = p.readiness().unwrap();
        assert!(r.edis_required());
        assert!(r.risk_precheck_passed());
        assert_eq!(r.funding_delta(), Decimal::from(150_000));
        assert_eq!(
            p.basket().legs()[0].churn_action(),
            Some(tantra_core::IndexChurnAction::ExitedDrop)
        );
    } else {
        panic!("expected action_proposal");
    }
}

#[test]
fn rejects_oversize_non_text_cell() {
    let big = format!("1{}", "0".repeat(64));
    assert_eq!(big.len(), 65);
    assert!(serde_json::from_value::<ArtifactBlock>(grid(json!([[big]]), "decimal")).is_err());
}

#[test]
fn inner_types_validate_standalone() {
    let m = json!({"label":"","value":"1","format":"percent"});
    assert!(serde_json::from_value::<Metric>(m).is_err());
    let c = json!({"key":"a","label":"x".repeat(129),"type":"text"});
    assert!(serde_json::from_value::<GridColumn>(c).is_err());
}

proptest! {
    #[test]
    fn decimal_cells_round_trip_exactly(mant in any::<i64>(), scale in 0u32..=18) {
        let d = Decimal::new(mant, scale);
        let cell = d.to_string();
        let b: ArtifactBlock = serde_json::from_value(grid(json!([[cell.clone()]]), "decimal")).unwrap();
        let again: ArtifactBlock = serde_json::from_str(&serde_json::to_string(&b).unwrap()).unwrap();
        prop_assert_eq!(&b, &again);
        if let ArtifactBlock::DataGrid(g) = again {
            prop_assert_eq!(g.rows()[0][0].parse::<Decimal>().unwrap(), d);
            prop_assert_eq!(&g.rows()[0][0], &cell);
        }
    }
}
