use std::{fs, path::PathBuf};

use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;
use tantra_research::{ResearchDossier, TradePlan};

fn check<T: DeserializeOwned + Serialize>(value: &Value, name: &str) {
    let parsed: T = serde_json::from_value(value.clone())
        .unwrap_or_else(|e| panic!("{name}: deserialize failed: {e}"));
    serde_json::to_value(&parsed).expect("serialize");
}

#[test]
fn research_golden_corpus_deserializes() {
    let mut seen = 0;
    for k in [10, 12] {
        let dir = PathBuf::from(format!("schema/golden/v{k}"));
        for entry in fs::read_dir(&dir).expect("golden dir") {
            let path = entry.expect("entry").path();
            let stem = path.file_stem().and_then(|s| s.to_str()).expect("stem");
            let type_name = stem.split("__").next().expect("type name");
            let value: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
            let name = path.display().to_string();
            match type_name {
                "TradePlan" => check::<TradePlan>(&value, &name),
                "ResearchDossier" => check::<ResearchDossier>(&value, &name),
                other => panic!("{name}: unknown golden type '{other}'"),
            }
            seen += 1;
        }
    }
    assert_eq!(seen, 3);
}
