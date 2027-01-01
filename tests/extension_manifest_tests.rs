//! Extension manifest wire contract (gap 0026 item 3).

use serde_json::{Value, json};
use tantra_core::{ExtensionManifest, ParamFieldSpec};

const GOLDEN: &str = r#"{"id":"momentum_screen.v1","version":"1.2.0","kind":"screener","title":"Momentum screen","description":"Top names by momentum","params":[{"key":"lookback","label":"Lookback","required":true,"type":{"kind":"integer","min":1,"max":252,"default":20}},{"key":"min_score","label":"Min score","required":false,"type":{"kind":"decimal","min":"0","max":"1","default":"0.5"}},{"key":"mode","label":"Mode","required":false,"type":{"kind":"choice","options":["fast","slow"],"default":"fast"}},{"key":"start","label":"Start","required":false,"type":{"kind":"date","default":"2026-01-01"}}],"outputs":["data_grid","action_proposal"]}"#;

fn base() -> Value {
    serde_json::from_str(GOLDEN).unwrap()
}

fn rejects(v: Value) {
    assert!(serde_json::from_value::<ExtensionManifest>(v).is_err());
}

#[test]
fn golden_round_trip() {
    let m: ExtensionManifest = serde_json::from_str(GOLDEN).unwrap();
    assert_eq!(serde_json::to_string(&m).unwrap(), GOLDEN);
    let back: ExtensionManifest =
        serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
    assert_eq!(m, back);
}

#[test]
fn rejects_bad_id() {
    for id in ["", "1abc", "Abc", "a b", &"a".repeat(65)] {
        let mut v = base();
        v["id"] = json!(id);
        rejects(v);
    }
}

#[test]
fn rejects_bad_semver() {
    for ver in ["1.2", "1.2.x", "1.2.3.4", "", "v1.2.3"] {
        let mut v = base();
        v["version"] = json!(ver);
        rejects(v);
    }
}

#[test]
fn rejects_duplicate_param_key() {
    let mut v = base();
    v["params"][1]["key"] = json!("lookback");
    rejects(v);
}

#[test]
fn rejects_too_many_params() {
    let mut v = base();
    let params: Vec<Value> = (0..65)
        .map(|i| json!({"key": format!("p{i}"), "label": "P", "type": {"kind": "boolean"}}))
        .collect();
    v["params"] = json!(params);
    rejects(v);
}

#[test]
fn rejects_default_outside_bounds() {
    let mut v = base();
    v["params"][0]["type"]["default"] = json!(500);
    rejects(v);
    let mut v = base();
    v["params"][1]["type"]["default"] = json!("2");
    rejects(v);
    let mut v = base();
    v["params"][0]["type"]["min"] = json!(300);
    rejects(v);
}

#[test]
fn rejects_choice_default_not_in_options() {
    let mut v = base();
    v["params"][2]["type"]["default"] = json!("medium");
    rejects(v);
}

#[test]
fn rejects_unknown_field() {
    let mut v = base();
    v["surprise"] = json!(1);
    rejects(v);
    let mut f = json!({"key":"a","label":"A","type":{"kind":"boolean"},"extra":true});
    assert!(serde_json::from_value::<ParamFieldSpec>(f.take()).is_err());
}

#[test]
fn rejects_empty_outputs() {
    let mut v = base();
    v["outputs"] = json!([]);
    rejects(v);
}
