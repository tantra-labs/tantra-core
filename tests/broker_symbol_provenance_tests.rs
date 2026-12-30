//! BrokerSymbolRef, Provenance and InstrumentKind wire tests.

use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;
use tantra_core::{
    BrokerSymbolRef, DataQuality, Exchange, Instrument, InstrumentId, InstrumentKind, LotUnitMode,
    Provenance, Quantity,
};

fn inst() -> Instrument {
    Instrument::try_new(
        InstrumentId::try_new(Exchange::Nse, "TCS").unwrap(),
        InstrumentKind::Equity,
        Quantity::try_new(Decimal::ONE).unwrap(),
        Decimal::new(5, 2),
    )
    .unwrap()
}

#[test]
fn try_new_rejects_blank_fields_and_defaults_multiplier() {
    assert!(BrokerSymbolRef::try_new(" ", "NSE_EQ", "1").is_err());
    assert!(BrokerSymbolRef::try_new("dhan", "", "1").is_err());
    assert!(BrokerSymbolRef::try_new("dhan", "NSE_EQ", "  ").is_err());
    let r = BrokerSymbolRef::try_new(" dhan ", "NSE_EQ", "11536").unwrap();
    assert_eq!(r.broker(), "dhan");
    assert_eq!(r.quotation_multiplier(), Decimal::ONE);
    assert_eq!(r.lot_unit_mode(), LotUnitMode::Units);
    assert!(r.clone().with_quotation_multiplier(Decimal::ZERO).is_err());
}

#[test]
fn deserialize_validates() {
    let bad = r#"{"broker":"","exchange_segment":"X","security_id":"1"}"#;
    assert!(serde_json::from_str::<BrokerSymbolRef>(bad).is_err());
    let zero =
        r#"{"broker":"b","exchange_segment":"X","security_id":"1","quotation_multiplier":"0"}"#;
    assert!(serde_json::from_str::<BrokerSymbolRef>(zero).is_err());
    let ok: BrokerSymbolRef =
        serde_json::from_str(r#"{"broker":"b","exchange_segment":"X","security_id":"1"}"#).unwrap();
    assert_eq!(ok.quotation_multiplier(), Decimal::ONE);
}

#[test]
fn instrument_broker_refs_round_trip_and_default() {
    let plain = inst();
    let json = serde_json::to_string(&plain).unwrap();
    assert!(!json.contains("broker_refs"));
    let back: Instrument = serde_json::from_str(&json).unwrap();
    assert!(back.broker_refs().is_empty());

    let r = BrokerSymbolRef::try_new("zerodha", "MCX", "42")
        .unwrap()
        .with_exchange_token("7")
        .with_lot_unit_mode(LotUnitMode::Contracts)
        .with_quotation_multiplier(Decimal::new(10, 0))
        .unwrap();
    let i = inst().with_broker_refs(vec![r.clone()]);
    let back: Instrument = serde_json::from_str(&serde_json::to_string(&i).unwrap()).unwrap();
    assert_eq!(back.broker_ref("zerodha"), Some(&r));
    assert!(back.broker_ref("dhan").is_none());
}

#[test]
fn provenance_round_trip() {
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    let p = Provenance::new("feed", DataQuality::Delayed, at).with_age_ms(15);
    let back: Provenance = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back, p);
    let p2 = Provenance::new("c", DataQuality::Unavailable, at);
    assert!(!serde_json::to_string(&p2).unwrap().contains("age_ms"));
    assert_eq!(
        serde_json::to_string(&DataQuality::Live).unwrap(),
        "\"live\""
    );
}

#[test]
fn instrument_kind_wire_strings() {
    use InstrumentKind::*;
    let all = [
        (Equity, "equity"),
        (Etf, "etf"),
        (Bond, "bond"),
        (Ipo, "ipo"),
        (Future, "future"),
        (Option, "option"),
        (Fx, "fx"),
        (Index, "index"),
        (MutualFund, "mutual_fund"),
        (Commodity, "commodity"),
        (Other, "other"),
    ];
    for (k, s) in all {
        assert_eq!(serde_json::to_string(&k).unwrap(), format!("\"{s}\""));
        assert_eq!(k.is_derivative(), matches!(k, Future | Option));
    }
}
