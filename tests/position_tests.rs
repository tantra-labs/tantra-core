use chrono::{NaiveDate, TimeZone, Utc};
use rust_decimal::Decimal;
use tantra_core::{
    AccountId, Exchange, InstrumentId, LotId, Money, PositionRecord, PositionSide, Price, Quantity,
    TaxLot,
};

fn lot(remaining: i64) -> TaxLot {
    TaxLot {
        lot_id: LotId::new("L1"),
        account_id: AccountId::new("A1"),
        instrument: InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        side: PositionSide::Long,
        entry_price: Price::try_new(Decimal::new(250050, 2)).unwrap(),
        quantity: Quantity::try_new(Decimal::from(10)).unwrap(),
        remaining_quantity: Quantity::try_new(Decimal::from(remaining)).unwrap(),
        entry_date: NaiveDate::from_ymd_opt(2026, 1, 1).unwrap(),
        created_at: Utc.timestamp_opt(0, 0).unwrap(),
        cost_basis: Money::inr(Decimal::new(2500500, 2)),
    }
}

#[test]
fn is_exhausted_tracks_remaining() {
    assert!(!lot(3).is_exhausted());
    assert!(lot(0).is_exhausted());
}

#[test]
fn position_record_serde_round_trip() {
    let rec = PositionRecord {
        account_id: AccountId::new("A1"),
        instrument: InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        side: PositionSide::Long,
        quantity: Quantity::try_new(Decimal::from(10)).unwrap(),
        avg_price: Price::try_new(Decimal::new(250050, 2)).unwrap(),
        realized_pnl: Money::inr(Decimal::ZERO),
        unrealized_pnl: Money::inr(Decimal::ZERO),
        lots: vec![lot(10)],
        updated_at: Utc.timestamp_opt(0, 0).unwrap(),
    };
    let back: PositionRecord = serde_json::from_str(&serde_json::to_string(&rec).unwrap()).unwrap();
    assert_eq!(rec, back);
}

#[test]
fn schemas_generate() {
    let t = serde_json::to_value(schemars::schema_for!(TaxLot)).unwrap();
    assert!(t["properties"]["remaining_quantity"].is_object());
    let p = serde_json::to_value(schemars::schema_for!(PositionRecord)).unwrap();
    assert!(p["properties"]["lots"].is_object());
}
