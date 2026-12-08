use tantra_research::schema::research_schema;

#[test]
fn research_schema_contains_moved_types() {
    let schema = research_schema();
    let defs = schema["definitions"].as_object().expect("definitions");
    for name in ["ResearchDossier", "ScreenerScanRequest", "TradePlan"] {
        assert!(defs.contains_key(name), "missing definition {name}");
    }
}
