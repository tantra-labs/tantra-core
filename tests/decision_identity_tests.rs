//! Typed identity helpers for decisions (risk gap 0012): validated `AlgoId`
//! parsing and qualified `EXCHANGE:SYMBOL` instrument parsing.

use proptest::prelude::*;
use tantra_core::*;

#[test]
fn algo_id_parse_accepts_valid_and_rejects_invalid() {
    assert_eq!(
        AlgoId::parse("momentum-alpha_1").unwrap().as_str(),
        "momentum-alpha_1"
    );
    for bad in [
        "",
        "abc",
        "has space",
        "semi;colon",
        &"a".repeat(33),
        "ünï-code",
    ] {
        assert!(AlgoId::parse(bad).is_err(), "{bad:?} must be rejected");
    }
}

#[test]
fn algo_id_format_constant_matches_decision_alias() {
    assert_eq!(AlgoId::FORMAT, Decision::ALGO_ID_FORMAT);
}

#[test]
fn qualified_instrument_roundtrip_and_rejections() {
    let id = InstrumentId::parse_qualified(" nfo : nifty ").unwrap();
    assert_eq!(id.exchange(), Exchange::Nfo);
    assert_eq!(id.symbol(), "NIFTY");
    for bad in ["RELIANCE", "NSE:", ":TCS", "XXX:TCS", "NSE:A:B"] {
        assert!(InstrumentId::parse_qualified(bad).is_err(), "{bad:?}");
    }
}

#[test]
fn decision_typed_algo_id() {
    let d = Decision::from_json_str(
        r#"{"action":"place_order","symbol":"TCS","side":"BUY","qty":"1","algo_id":"algo-1234"}"#,
    )
    .unwrap();
    assert_eq!(d.typed_algo_id().unwrap(), Some(AlgoId::new("algo-1234")));
    let hold = Decision::Hold { reason: None };
    assert_eq!(hold.typed_algo_id().unwrap(), None);
    let all = Decision::CancelAll {
        algo_id: Some("x".into()),
        reason: None,
    };
    assert!(all.typed_algo_id().is_err());
}

proptest! {
    #[test]
    fn algo_id_parse_matches_format(s in "[A-Za-z0-9_-]{4,32}") {
        let id = AlgoId::parse(&s).unwrap();
        prop_assert_eq!(id.as_str(), s.as_str());
        prop_assert_eq!(AlgoId::parse(id.to_string()).unwrap(), id);
    }

    #[test]
    fn algo_id_parse_rejects_out_of_format(s in "\\PC{0,40}") {
        let ok = (4..=32).contains(&s.len())
            && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        prop_assert_eq!(AlgoId::parse(&s).is_ok(), ok);
    }

    #[test]
    fn qualified_instrument_roundtrips(sym in "[A-Z0-9]{1,12}", ex in 0usize..5) {
        let exchange = [Exchange::Nse, Exchange::Bse, Exchange::Nfo, Exchange::Mcx, Exchange::Cds][ex];
        let q = format!("{}:{}", exchange.as_str(), sym);
        let id = InstrumentId::parse_qualified(&q).unwrap();
        prop_assert_eq!(id.exchange(), exchange);
        prop_assert_eq!(id.symbol(), sym.as_str());
    }
}
