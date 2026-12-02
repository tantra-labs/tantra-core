//! Root gap 0010 step 7: shared order-lifecycle golden fixture (core side).

use serde_json::Value;
use tantra_core::OrderRequest;

const FIXTURE: &str = include_str!("../schema/golden/order_lifecycle_golden.json");

#[test]
fn order_request_round_trips_and_matches_fixture_ids() {
    let fx: Value = serde_json::from_str(FIXTURE).unwrap();
    let raw = fx["order_request"].clone();
    let req: OrderRequest = serde_json::from_value(raw.clone()).unwrap();
    assert_eq!(
        req.client_order_id.as_uuid().to_string(),
        fx["client_order_id"].as_str().unwrap()
    );
    assert_eq!(req.algo_id.to_string(), fx["algo_id"].as_str().unwrap());
    assert_eq!(serde_json::to_value(&req).unwrap(), raw);
}
