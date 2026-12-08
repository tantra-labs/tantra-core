use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use tantra_research::MaKind;

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct MaTriples {
    #[serde(with = "tantra_core::decimal_wire::triple_vec")]
    t: Vec<(MaKind, u32, Decimal)>,
}

#[test]
fn triple_vec_with_ma_kind() {
    let v = MaTriples {
        t: vec![(MaKind::Ema, 20, d("1.50"))],
    };
    let j = serde_json::to_string(&v).unwrap();
    assert_eq!(j, r#"{"t":[["ema",20,"1.5"]]}"#);
    assert_eq!(
        serde_json::from_str::<MaTriples>(&j).unwrap().t[0].2,
        d("1.5")
    );
}
