use rust_decimal::Decimal;
use tantra_core::{Exchange, InstrumentId};
use tantra_research::*;

fn instrument() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

#[test]
fn test_screener_scan_request_roundtrip() {
    let predicate = ScreenerFilterPredicate::new(
        MetricRef(MetricKeySpec::new("rsi_14").with_period(MetricPeriod::D1)),
        FilterOp::Gt,
        PredicateValue::Decimal(Decimal::from(70)),
    );
    let request = ScreenerScanRequest {
        universe: Some(vec![instrument()]),
        filters: ScreenerFilterGroup::and(vec![ScreenerFilterItem::Predicate(predicate)]),
        sort: None,
        limit: Some(50),
    };
    let json = serde_json::to_string(&request).unwrap();
    let decoded: ScreenerScanRequest = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, request);

    let row = ScreenerRow {
        instrument: instrument(),
        metrics: std::collections::BTreeMap::from([("rsi_14".to_string(), Decimal::from(72))]),
    };
    let response = ScreenerScanResponse {
        rows: vec![row],
        total_matched: 1,
    };
    assert_eq!(response.rows.len(), 1);
    assert_eq!(response.total_matched, 1);
}
