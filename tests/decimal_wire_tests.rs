//! Canonical Decimal wire format (gap 0010): golden vectors, rejection of
//! floats, Option/Vec variants, struct round trips and proptest invariants.

use proptest::prelude::*;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use tantra_core::*;

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct One(#[serde(with = "tantra_core::decimal_wire")] Decimal);

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Opt {
    #[serde(default, with = "tantra_core::decimal_wire::option")]
    v: Option<Decimal>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Many {
    #[serde(with = "tantra_core::decimal_wire::vec")]
    v: Vec<Decimal>,
}

#[derive(Deserialize)]
struct Golden {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    input: String,
    canonical: Option<String>,
    accepted: bool,
}

fn ser(d: Decimal) -> String {
    serde_json::to_string(&One(d)).unwrap()
}

#[test]
fn golden_vectors() {
    let g: Golden = serde_json::from_str(include_str!("golden/decimal_wire.json")).unwrap();
    for c in g.cases {
        let r = serde_json::from_str::<One>(&c.input);
        if c.accepted {
            let d = r.unwrap_or_else(|e| panic!("{} rejected: {e}", c.input)).0;
            assert_eq!(
                ser(d),
                format!("\"{}\"", c.canonical.unwrap()),
                "{}",
                c.input
            );
        } else {
            assert!(r.is_err(), "{} should be rejected", c.input);
        }
    }
}

#[test]
fn serialize_is_normalised_string() {
    assert_eq!(ser(Decimal::from_str("1.50").unwrap()), "\"1.5\"");
    assert_eq!(ser(Decimal::from_str("-0.00").unwrap()), "\"0\"");
    assert_eq!(ser(Decimal::new(1, 0) * Decimal::from(100)), "\"100\"");
}

#[test]
fn option_variants() {
    assert_eq!(
        serde_json::to_string(&Opt {
            v: Decimal::from_str("2.50").ok()
        })
        .unwrap(),
        r#"{"v":"2.5"}"#
    );
    assert_eq!(
        serde_json::to_string(&Opt { v: None }).unwrap(),
        r#"{"v":null}"#
    );
    assert_eq!(serde_json::from_str::<Opt>("{}").unwrap(), Opt { v: None });
    assert_eq!(
        serde_json::from_str::<Opt>(r#"{"v":null}"#).unwrap().v,
        None
    );
    assert_eq!(
        serde_json::from_str::<Opt>(r#"{"v":"1E+2"}"#).unwrap().v,
        Some(Decimal::from(100))
    );
    assert!(serde_json::from_str::<Opt>(r#"{"v":1.5}"#).is_err());
}

#[test]
fn vec_variants() {
    let m: Many = serde_json::from_str(r#"{"v":["1.50",2,"1E+1"]}"#).unwrap();
    assert_eq!(
        serde_json::to_string(&m).unwrap(),
        r#"{"v":["1.5","2","10"]}"#
    );
    assert!(serde_json::from_str::<Many>(r#"{"v":[1.5]}"#).is_err());
}

#[test]
fn money_and_price_band_round_trip() {
    let m = Money::new(Decimal::from_str("1250.50").unwrap(), Currency::Inr);
    let j = serde_json::to_string(&m).unwrap();
    assert_eq!(j, r#"{"amount":"1250.5","currency":"Inr"}"#);
    assert_eq!(serde_json::from_str::<Money>(&j).unwrap(), m);
    assert!(serde_json::from_str::<Money>(r#"{"amount":1250.5,"currency":"INR"}"#).is_err());

    let p = |s: &str| Price::try_new(Decimal::from_str(s).unwrap()).unwrap();
    let b = PriceBand::try_from_parts(
        p("90"),
        p("110"),
        p("100"),
        Some(Decimal::from_str("0.10").unwrap()),
    )
    .unwrap();
    let j = serde_json::to_string(&b).unwrap();
    assert!(j.contains(r#""band_pct":"0.1""#), "{j}");
    assert_eq!(serde_json::from_str::<PriceBand>(&j).unwrap(), b);
}

fn any_decimal() -> impl Strategy<Value = Decimal> {
    (any::<i64>(), 0u32..=18).prop_map(|(n, s)| Decimal::new(n, s))
}

proptest! {
    #[test]
    fn round_trip_value_and_idempotence(d in any_decimal()) {
        let s1 = ser(d);
        let back: One = serde_json::from_str(&s1).unwrap();
        prop_assert_eq!(back.0, d);
        prop_assert_eq!(ser(back.0), s1);
    }

    #[test]
    fn scale_does_not_change_bytes(n in -1_000_000i64..1_000_000, extra in 0u32..6) {
        let a = Decimal::new(n, 2);
        let mut b = a;
        b.rescale(2 + extra);
        prop_assert_eq!(ser(a), ser(b));
    }
}

// ---- nested shapes (gap 0010 item 2) ----

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Pair {
    #[serde(with = "tantra_core::decimal_wire::pair")]
    p: (Decimal, Decimal),
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Map {
    #[serde(with = "tantra_core::decimal_wire::btree_map_string")]
    m: std::collections::BTreeMap<String, Decimal>,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Triples {
    #[serde(with = "tantra_core::decimal_wire::triple_vec")]
    t: Vec<(String, u32, Decimal)>,
}

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

#[test]
fn pair_golden_round_trip_and_rejects_float() {
    let v = Pair {
        p: (d("1.50"), d("2.0")),
    };
    let j = serde_json::to_string(&v).unwrap();
    assert_eq!(j, r#"{"p":["1.5","2"]}"#);
    let back: Pair = serde_json::from_str(&j).unwrap();
    assert_eq!(back.p, (d("1.5"), d("2")));
    assert!(serde_json::from_str::<Pair>(r#"{"p":[1.5,"2"]}"#).is_err());
    assert!(serde_json::from_str::<Pair>(r#"{"p":["1"]}"#).is_err());
}

#[test]
fn btree_map_golden_round_trip_and_rejects_float() {
    let mut m = std::collections::BTreeMap::new();
    m.insert("rsi".to_string(), d("55.50"));
    m.insert("vol".to_string(), d("1E+2"));
    let j = serde_json::to_string(&Map { m }).unwrap();
    assert_eq!(j, r#"{"m":{"rsi":"55.5","vol":"100"}}"#);
    let back: Map = serde_json::from_str(&j).unwrap();
    assert_eq!(back.m["rsi"], d("55.5"));
    assert!(serde_json::from_str::<Map>(r#"{"m":{"a":1.5}}"#).is_err());
}

#[test]
fn triple_vec_golden_round_trip_and_rejects_float() {
    let v = Triples {
        t: vec![("ema".to_string(), 20, d("101.250"))],
    };
    let j = serde_json::to_string(&v).unwrap();
    assert_eq!(j, r#"{"t":[["ema",20,"101.25"]]}"#);
    let back: Triples = serde_json::from_str(&j).unwrap();
    assert_eq!(
        back,
        Triples {
            t: vec![("ema".to_string(), 20, d("101.25"))]
        }
    );
    assert!(serde_json::from_str::<Triples>(r#"{"t":[["ema",20,1.5]]}"#).is_err());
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
