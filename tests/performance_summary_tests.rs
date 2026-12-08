use tantra_core::PerformanceSummary;

const RAW: &str = include_str!("golden/performance_summary.json");

#[test]
fn golden_round_trip() {
    let parsed: PerformanceSummary = serde_json::from_str(RAW).unwrap();
    let expected: serde_json::Value = serde_json::from_str(RAW).unwrap();
    assert_eq!(serde_json::to_value(&parsed).unwrap(), expected);
    let again: PerformanceSummary =
        serde_json::from_str(&serde_json::to_string(&parsed).unwrap()).unwrap();
    assert_eq!(again, parsed);
}

#[test]
fn decimal_money_serialised_as_string() {
    let parsed: PerformanceSummary = serde_json::from_str(RAW).unwrap();
    let v = serde_json::to_value(&parsed).unwrap();
    assert!(v["trades"]["gross_profit"].is_string());
    assert!(v["trades"]["avg_win"].is_string());
    assert!(v["equity"]["max_drawdown"].is_string());
    assert!(v["trades"]["win_rate"].is_f64());
    assert!(v["equity"]["sortino"].is_null());
}

#[test]
fn rejects_unknown_fields() {
    let mut v: serde_json::Value = serde_json::from_str(RAW).unwrap();
    v["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<PerformanceSummary>(v).is_err());
    let mut v: serde_json::Value = serde_json::from_str(RAW).unwrap();
    v["trades"]["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<PerformanceSummary>(v).is_err());
}

#[test]
fn rejects_float_money() {
    let mut v: serde_json::Value = serde_json::from_str(RAW).unwrap();
    v["trades"]["total_pnl"] = serde_json::json!(1.5);
    assert!(serde_json::from_value::<PerformanceSummary>(v).is_err());
}
