use chrono::Utc;
use tantra_core::*;

fn inst() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

fn px(s: &str) -> Price {
    Price::from_rupees(s).unwrap()
}

fn qty(n: i64) -> Quantity {
    Quantity::from_u64(n as u64)
}

#[test]
fn stats_round_trips_and_omits_absent_fields() {
    let now = Utc::now();
    let tick = Tick::Stats {
        instrument: inst(),
        last_price: None,
        stats: SessionStats {
            oi: Some(qty(1200)),
            prev_close: Some(px("100.50")),
            ..Default::default()
        },
        exchange_ts: now,
        receive_ts: now,
    };
    let json = serde_json::to_string(&tick).unwrap();
    assert!(!json.contains("\"open\""));
    let back: Tick = serde_json::from_str(&json).unwrap();
    assert_eq!(back, tick);
    assert_eq!(back.last_price(), None);
    assert_eq!(back.instrument(), &inst());
    assert_eq!(back.receive_ts(), now);
}

#[test]
fn old_depth_json_without_stats_parses() {
    let now = Utc::now();
    let tick = Tick::Depth {
        instrument: inst(),
        bids: vec![],
        asks: vec![],
        last_price: Some(px("10.00")),
        exchange_ts: now,
        receive_ts: now,
        stats: None,
    };
    let json = serde_json::to_string(&tick).unwrap();
    assert!(!json.contains("stats"));
    let back: Tick = serde_json::from_str(&json).unwrap();
    assert_eq!(back, tick);
}

#[test]
fn last_price_per_variant() {
    let now = Utc::now();
    let ltp = Tick::Ltp {
        instrument: inst(),
        price: px("5.00"),
        volume: qty(1),
        exchange_ts: now,
        receive_ts: now,
    };
    assert_eq!(ltp.last_price(), Some(px("5.00")));
    let stats = Tick::Stats {
        instrument: inst(),
        last_price: Some(px("6.00")),
        stats: SessionStats::default(),
        exchange_ts: now,
        receive_ts: now,
    };
    assert_eq!(stats.last_price(), Some(px("6.00")));
}
