//! Tests for the additive dossier display fields (gap 0013, schema v17).

use serde_json::{Value, json};
use tantra_core::OptionsCapitalCheck;
use tantra_research::ResearchDossier;

fn golden() -> Value {
    let plan: Value = serde_json::from_str(
        &std::fs::read_to_string("schema/golden/trade_plan_long_signal_golden.json").unwrap(),
    )
    .unwrap();
    let mut g: Value = serde_json::from_str(
        &std::fs::read_to_string("tests/golden/dossier_display_fields.json").unwrap(),
    )
    .unwrap();
    g["candidates"][0]["plan"] = plan;
    g
}

fn parse(v: Value) -> Result<ResearchDossier, serde_json::Error> {
    serde_json::from_value(v)
}

fn inr(a: &str) -> Value {
    json!({"amount": a, "currency": "Inr"})
}

#[test]
fn v12_dossier_without_new_fields_still_parses() {
    let raw = std::fs::read_to_string("schema/golden/v12/ResearchDossier__capital_deployment.json")
        .unwrap();
    let v: Value = serde_json::from_str(&raw).unwrap();
    let d = parse(v.clone()).unwrap();
    // New fields are omitted on re-serialisation when absent.
    let out = serde_json::to_string(&d).unwrap();
    for k in [
        "instrument_weights_",
        "marginal_risk_contribution",
        "\"validation\"",
        "\"path\"",
        "twrr",
        "benchmark_xirr",
    ] {
        assert!(!out.contains(k), "unexpected {k}");
    }
}

#[test]
fn v12_options_check_without_new_fields_still_parses() {
    let raw = std::fs::read_to_string(
        "../../schema/golden/v12/OptionsCapitalCheck__refused_small_capital.json",
    )
    .unwrap();
    let v: Value = serde_json::from_str(&raw).unwrap();
    let c: OptionsCapitalCheck = serde_json::from_value(v.clone()).unwrap();
    assert!(c.lot_size().is_none());
    assert_eq!(serde_json::to_value(&c).unwrap(), v);
}

#[test]
fn populated_golden_round_trips() {
    let g = golden();
    let d = parse(g.clone()).unwrap();
    assert_eq!(serde_json::to_value(&d).unwrap(), g);
    let pi = d.portfolio_impact().unwrap();
    assert_eq!(pi.instrument_weights_before().len(), 1);
    assert_eq!(pi.instrument_weights_after().len(), 2);
    let cf = d.cash_flow().unwrap();
    assert_eq!(cf.path().len(), 2);
    assert!(cf.twrr().is_some() && cf.benchmark_xirr().is_some());
}

#[test]
fn options_check_extra_fields_round_trip() {
    let mut v: Value = serde_json::from_str(
        &std::fs::read_to_string(
            "../../schema/golden/v12/OptionsCapitalCheck__refused_small_capital.json",
        )
        .unwrap(),
    )
    .unwrap();
    v["lot_size"] = json!(75);
    v["lot_cost"] = inr("12000");
    v["span_margin"] = inr("9000");
    v["exposure_margin"] = inr("4000");
    v["spread_hedge_benefit"] = inr("1000");
    let c: OptionsCapitalCheck = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(c.lot_size(), Some(75));
    assert_eq!(serde_json::to_value(&c).unwrap(), v);

    for (k, bad) in [
        ("lot_cost", json!({"amount": "1", "currency": "Usd"})),
        ("span_margin", json!({"amount": "1", "currency": "Usd"})),
        (
            "exposure_margin",
            json!({"amount": "-1", "currency": "Inr"}),
        ),
        (
            "spread_hedge_benefit",
            json!({"amount": "1", "currency": "Usd"}),
        ),
    ] {
        let mut w = v.clone();
        w[k] = bad;
        assert!(
            serde_json::from_value::<OptionsCapitalCheck>(w).is_err(),
            "{k}"
        );
    }
    let mut w = v.clone();
    w["lot_size"] = json!(0);
    assert!(serde_json::from_value::<OptionsCapitalCheck>(w).is_err());
}

#[test]
fn rejects_invalid_instrument_weights() {
    for (path, val) in [
        ("instrument_weights_before", "1.5"),
        ("instrument_weights_after", "-0.1"),
    ] {
        let mut g = golden();
        g["portfolio_impact"][path][0]["weight"] = json!(val);
        assert!(parse(g).is_err(), "{path} {val}");
    }
    // duplicate instrument
    let mut g = golden();
    let first = g["portfolio_impact"]["instrument_weights_after"][0].clone();
    g["portfolio_impact"]["instrument_weights_after"] = json!([first.clone(), first]);
    assert!(parse(g).is_err());
}

#[test]
fn rejects_invalid_projection_paths() {
    // p10 > p50
    let mut g = golden();
    g["cash_flow"]["path"][0]["value_p10"] = inr("10500");
    assert!(parse(g).is_err());
    // p50 > p90
    let mut g = golden();
    g["cash_flow"]["path"][0]["value_p90"] = inr("9950");
    assert!(parse(g).is_err());
    // currency mismatch
    let mut g = golden();
    g["cash_flow"]["path"][0]["contributed"] = json!({"amount": "10000", "currency": "Usd"});
    assert!(parse(g).is_err());
    let mut g = golden();
    g["cash_flow"]["path"][0]["residual_cash"] = json!({"amount": "5", "currency": "Usd"});
    assert!(parse(g).is_err());
    // unsorted / duplicate dates
    let mut g = golden();
    g["cash_flow"]["path"][1]["date_ist"] = json!("2026-11-01");
    assert!(parse(g).is_err());
    let mut g = golden();
    g["cash_flow"]["path"][1]["date_ist"] = json!("2026-12-01");
    assert!(parse(g).is_err());
    // sleeve weight out of range
    let mut g = golden();
    g["cash_flow"]["path"][0]["sleeve_weights"][0]["weight"] = json!("2");
    assert!(parse(g).is_err());
    // unknown field in point
    let mut g = golden();
    g["cash_flow"]["path"][0]["bogus"] = json!(1);
    assert!(parse(g).is_err());
}

#[test]
fn schema_registers_new_types() {
    let s = tantra_research::schema::research_schema().to_string();
    assert!(s.contains("ProjectionPoint") && s.contains("InstrumentWeight"));
}
