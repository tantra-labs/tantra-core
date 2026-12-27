//! Integration tests for `TradeManager` and canonical `TradePlanSpec` presets.

use chrono::{TimeZone, Utc};
use rust_decimal::Decimal;

use tantra_core::market::Bar;
use tantra_core::order::OrderSide;
use tantra_core::signal::Timeframe;
use tantra_core::types::{InstrumentId, Money, Price, Quantity};
use tantra_research::{
    BarSnapshot, BreakevenTrigger, EntryRule, MaKind, PlanError, PlannedTarget, StopRule, TimeStop,
    TradeAction, TradeManager, TradePlan, TrailRule, TrailSpec, list_presets, preset_spec,
};

fn ts() -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 15, 14, 30, 0).unwrap()
}

fn bar(open: Decimal, high: Decimal, low: Decimal, close: Decimal) -> Bar {
    Bar {
        instrument: InstrumentId::parse_qualified("NSE:RELIANCE").unwrap(),
        interval: Timeframe::D1,
        open: Price::new(open),
        high: Price::new(high),
        low: Price::new(low),
        close: Price::new(close),
        volume: Quantity::new(Decimal::from(1000)),
        timestamp: ts(),
    }
}

fn sample_long_plan() -> TradePlan {
    TradePlan {
        instrument: InstrumentId::parse_qualified("NSE:RELIANCE").unwrap(),
        side: OrderSide::Buy,
        entry: Price::new(Decimal::from(100)),
        initial_stop: Price::new(Decimal::from(95)),
        risk_per_unit: Decimal::from(5),
        quantity: Quantity::new(Decimal::from(100)),
        risk_at_stake: Money::inr(Decimal::from(500)),
        targets: vec![
            PlannedTarget {
                price: Price::new(Decimal::from(110)),
                qty: Quantity::new(Decimal::from(50)),
                reason: "target at 2R".to_string(),
            },
            PlannedTarget {
                price: Price::new(Decimal::from(115)),
                qty: Quantity::new(Decimal::from(50)),
                reason: "target at 3R".to_string(),
            },
        ],
        trail: TrailSpec {
            rule: TrailRule::Atr { mult: Decimal::ONE },
            activation_after_r: Decimal::from(2),
            breakeven_after: Some(BreakevenTrigger::AfterFirstTarget),
            time_stop: Some(TimeStop {
                bars: 3,
                min_progress_r: Decimal::new(5, 1),
                timeframe: Timeframe::D1,
            }),
        },
        reward_risk: Decimal::from(2),
        spec_version: 1,
        rationale: "test plan".to_string(),
    }
}

#[test]
fn presets_list_and_load_all_four_canonical_specs() {
    let presets = list_presets();
    assert_eq!(
        presets,
        vec!["atr_swing", "ee_plus", "pattern_breakout", "qullamaggie"]
    );

    let qulla = preset_spec("qullamaggie").expect("qullamaggie preset");
    assert_eq!(qulla.preset_id, "qullamaggie");
    assert!(matches!(qulla.entry, EntryRule::OpeningRangeBreak { .. }));
    assert!(matches!(qulla.stop, StopRule::DayExtreme));
    assert!(matches!(
        qulla.trail.rule,
        TrailRule::CloseMa {
            kind: MaKind::Sma,
            period: 10
        }
    ));

    let ee = preset_spec("ee_plus").expect("ee_plus preset");
    assert_eq!(ee.preset_id, "ee_plus");
    assert!(matches!(ee.entry, EntryRule::Market));
    assert!(matches!(ee.stop, StopRule::LevelBand { .. }));
    assert!(ee.trail.time_stop.is_some());

    let atr = preset_spec("atr_swing").expect("atr_swing preset");
    assert_eq!(atr.preset_id, "atr_swing");
    assert!(matches!(atr.stop, StopRule::AtrMultiple { .. }));
    assert!(matches!(atr.trail.rule, TrailRule::Chandelier { .. }));
    assert_eq!(atr.targets.legs.len(), 2);

    let pat = preset_spec("pattern_breakout").expect("pattern_breakout preset");
    assert_eq!(pat.preset_id, "pattern_breakout");
    assert!(matches!(
        pat.entry,
        EntryRule::PatternBreakout { buffer_ticks: 1 }
    ));
    assert!(matches!(pat.stop, StopRule::PatternInvalidation { .. }));

    assert_eq!(
        preset_spec("unknown"),
        Err(PlanError::MissingInput("preset"))
    );
}

#[test]
fn same_bar_stop_and_target_triggers_stop_first() {
    let mut mgr = TradeManager::new(sample_long_plan());
    mgr.on_entry_fill(
        Price::new(Decimal::from(100)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );

    // Wide bar hits both stop (95) and target (110). Stop must win.
    let wide = bar(
        Decimal::from(100),
        Decimal::from(115),
        Decimal::from(94),
        Decimal::from(112),
    );
    let actions = mgr.on_bar(&wide, &BarSnapshot::default());
    assert_eq!(
        actions,
        vec![TradeAction::ExitAll {
            price: Some(Price::new(Decimal::from(95))),
            reason: "stop_loss".to_string(),
        }]
    );
    assert!(mgr.is_closed());
    assert_eq!(mgr.remaining_qty(), Quantity::ZERO);
}

#[test]
fn on_entry_fill_reanchors_one_r_and_targets_and_breakeven() {
    let mut mgr = TradeManager::new(sample_long_plan());
    // Fill at 101 instead of 100 -> 1R = |101 - 95| = 6; 2R target = 101 + 12 = 113.
    mgr.on_entry_fill(
        Price::new(Decimal::from(101)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );

    // Bar reaching 111 would hit old 110 target, but NOT re-anchored 113 target.
    let b1 = bar(
        Decimal::from(102),
        Decimal::from(111),
        Decimal::from(101),
        Decimal::from(110),
    );
    let actions1 = mgr.on_bar(&b1, &BarSnapshot::default());
    assert!(actions1.is_empty());
    assert_eq!(mgr.remaining_qty(), Quantity::new(Decimal::from(100)));
    assert_eq!(mgr.current_stop(), Price::new(Decimal::from(95)));

    // Bar reaching 113 triggers first target (50 qty) and moves stop to breakeven (101).
    let b2 = bar(
        Decimal::from(110),
        Decimal::from(113),
        Decimal::from(109),
        Decimal::from(112),
    );
    let actions2 = mgr.on_bar(&b2, &BarSnapshot::default());
    assert_eq!(
        actions2,
        vec![
            TradeAction::PartialExit {
                quantity: Quantity::new(Decimal::from(50)),
                price: Some(Price::new(Decimal::from(113))),
                reason: "target at 2R".to_string(),
            },
            TradeAction::MoveStop {
                new_stop: Price::new(Decimal::from(101)),
                reason: "breakeven".to_string(),
            },
        ]
    );
    assert_eq!(mgr.remaining_qty(), Quantity::new(Decimal::from(50)));
    assert_eq!(mgr.current_stop(), Price::new(Decimal::from(101)));
}

#[test]
fn monotone_trailing_stop_never_loosens_and_session_close_exits() {
    let mut mgr = TradeManager::new(sample_long_plan());
    mgr.on_entry_fill(
        Price::new(Decimal::from(100)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );

    // Bar reaches 110 (2R), ATR = 3 -> candidate trail = 110 - 3 = 107.
    let b1 = bar(
        Decimal::from(101),
        Decimal::from(110),
        Decimal::from(100),
        Decimal::from(109),
    );
    let snap1 = BarSnapshot {
        atr: Some(Decimal::from(3)),
        ..Default::default()
    };
    let actions1 = mgr.on_bar(&b1, &snap1);
    assert!(actions1.contains(&TradeAction::MoveStop {
        new_stop: Price::new(Decimal::from(107)),
        reason: "atr_trail".to_string(),
    }));
    assert_eq!(mgr.current_stop(), Price::new(Decimal::from(107)));

    // ATR widens to 6 -> candidate = 110 - 6 = 104 < 107; stop MUST NOT loosen.
    let b2 = bar(
        Decimal::from(109),
        Decimal::from(110),
        Decimal::from(108),
        Decimal::from(109),
    );
    let snap2 = BarSnapshot {
        atr: Some(Decimal::from(6)),
        ..Default::default()
    };
    let actions2 = mgr.on_bar(&b2, &snap2);
    assert!(actions2.is_empty());
    assert_eq!(mgr.current_stop(), Price::new(Decimal::from(107)));

    // Session close time-stop test: 3 bars held with close < 0.5R (102.5).
    let mut ts_mgr = TradeManager::new(sample_long_plan());
    ts_mgr.on_entry_fill(
        Price::new(Decimal::from(100)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );
    let flat_bar = bar(
        Decimal::from(100),
        Decimal::from(102),
        Decimal::from(99),
        Decimal::from(101),
    );
    assert!(
        ts_mgr
            .on_session_close(Timeframe::D1, &flat_bar, &BarSnapshot::default())
            .is_empty()
    );
    assert!(
        ts_mgr
            .on_session_close(Timeframe::D1, &flat_bar, &BarSnapshot::default())
            .is_empty()
    );
    let close_actions = ts_mgr.on_session_close(Timeframe::D1, &flat_bar, &BarSnapshot::default());
    assert_eq!(
        close_actions,
        vec![TradeAction::ExitAll {
            price: None,
            reason: "time_stop".to_string(),
        }]
    );
    assert!(ts_mgr.is_closed());

    // Session close MA exit test (qullamaggie style CloseMa).
    let mut ma_plan = sample_long_plan();
    ma_plan.trail.rule = TrailRule::CloseMa {
        kind: MaKind::Sma,
        period: 10,
    };
    ma_plan.trail.time_stop = None;
    let mut ma_mgr = TradeManager::new(ma_plan);
    ma_mgr.on_entry_fill(
        Price::new(Decimal::from(100)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );
    let below_ma_bar = bar(
        Decimal::from(102),
        Decimal::from(103),
        Decimal::from(99),
        Decimal::from(99),
    );
    let ma_snap = BarSnapshot {
        ma_value: Some(Decimal::from(101)),
        ..Default::default()
    };
    let ma_actions = ma_mgr.on_session_close(Timeframe::D1, &below_ma_bar, &ma_snap);
    assert_eq!(
        ma_actions,
        vec![TradeAction::ExitAll {
            price: None,
            reason: "close_below_ma".to_string(),
        }]
    );
    assert!(ma_mgr.is_closed());
}

#[test]
fn trade_manager_serde_json_roundtrip() {
    let mut mgr = TradeManager::new(sample_long_plan());
    mgr.on_entry_fill(
        Price::new(Decimal::from(100)),
        Quantity::new(Decimal::from(100)),
        ts(),
    );

    let json = serde_json::to_string(&mgr).expect("serialize TradeManager");
    let decoded: TradeManager = serde_json::from_str(&json).expect("deserialize TradeManager");
    assert_eq!(mgr, decoded);
}
