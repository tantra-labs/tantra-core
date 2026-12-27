//! Unit tests for `tantra_core::signals` (Plan 0003, Phase 4).

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use tantra_core::{
    CoreError, Exchange, InstrumentId, LevelId, Money, OrderSide, PartialLadderSpec,
    PartialTranche, PortError, PositionIntent, PositionSide, PositionSizer, PositionSizingRequest,
    PositionSizingResult, Price, Quantity, RiskBudget, Signal, SignalDirection, SignalHorizon,
    SignalKind, SizingMethod, StopEdgeKind, StopInvalidationMode, StrategySignal, Timeframe,
    calculate_position_size,
};

fn dec(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn ts() -> DateTime<Utc> {
    DateTime::parse_from_rfc3339("2026-01-15T14:35:00Z")
        .unwrap()
        .with_timezone(&Utc)
}

fn instrument() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}

fn signal() -> StrategySignal {
    StrategySignal::new(
        OrderSide::Buy,
        SignalKind::Breakout,
        vec![LevelId(3), LevelId(8)],
        dec("90"),
        instrument(),
        ts(),
    )
    .unwrap()
}

#[test]
fn strategy_signal_rejects_empty_ref_levels() {
    let err = StrategySignal::new(
        OrderSide::Buy,
        SignalKind::Retest,
        vec![],
        dec("50"),
        instrument(),
        ts(),
    )
    .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));
}

#[test]
fn strategy_signal_rejects_confidence_out_of_range() {
    assert!(
        StrategySignal::new(
            OrderSide::Buy,
            SignalKind::Breakout,
            vec![LevelId(1)],
            dec("-1"),
            instrument(),
            ts(),
        )
        .is_err()
    );
    assert!(
        StrategySignal::new(
            OrderSide::Buy,
            SignalKind::Breakout,
            vec![LevelId(1)],
            dec("101"),
            instrument(),
            ts(),
        )
        .is_err()
    );
    // Boundary values are legal.
    assert!(
        StrategySignal::new(
            OrderSide::Buy,
            SignalKind::Breakout,
            vec![LevelId(1)],
            dec("0"),
            instrument(),
            ts(),
        )
        .is_ok()
    );
    assert!(
        StrategySignal::new(
            OrderSide::Buy,
            SignalKind::Breakout,
            vec![LevelId(1)],
            dec("100"),
            instrument(),
            ts(),
        )
        .is_ok()
    );
}

#[test]
fn strategy_signal_to_signal_buy_maps_fields() {
    let s = signal();
    let out: Signal = s.clone().into();
    assert_eq!(out.instrument, instrument());
    assert_eq!(out.direction, SignalDirection::Bullish);
    assert_eq!(out.horizon, SignalHorizon::Intraday);
    assert_eq!(out.timeframe, Timeframe::M1);
    assert_eq!(out.strength, dec("0.90"));
    assert_eq!(out.generated_by, "strategy_signal");
    assert_eq!(out.timestamp, ts());
    assert_eq!(out.entry_price, None);
    assert_eq!(out.stop_loss, None);
    assert_eq!(out.take_profit, None);
}

#[test]
fn strategy_signal_to_signal_sell_is_bearish() {
    let s = StrategySignal::new(
        OrderSide::Sell,
        SignalKind::Reversal,
        vec![LevelId(3)],
        dec("75"),
        instrument(),
        ts(),
    )
    .unwrap();
    let out: Signal = s.into();
    assert_eq!(out.direction, SignalDirection::Bearish);
    assert_eq!(out.strength, dec("0.75"));
}

#[test]
fn strategy_signal_serde_roundtrip() {
    let s = signal();
    let json = serde_json::to_string(&s).unwrap();
    let decoded: StrategySignal = serde_json::from_str(&json).unwrap();
    assert_eq!(s, decoded);
}

#[test]
fn position_intent_requires_positive_quantity() {
    let err = PositionIntent::new(
        instrument(),
        OrderSide::Buy,
        Quantity::from_u64(0),
        Money::inr(dec("50000")),
        dec("0.25"),
    )
    .unwrap_err();
    assert!(matches!(err, CoreError::Validation(_)));
}

#[test]
fn position_intent_rejects_out_of_range_max_fraction() {
    assert!(
        PositionIntent::new(
            instrument(),
            OrderSide::Buy,
            Quantity::from_u64(10),
            Money::inr(dec("50000")),
            dec("-0.1"),
        )
        .is_err()
    );
    assert!(
        PositionIntent::new(
            instrument(),
            OrderSide::Buy,
            Quantity::from_u64(10),
            Money::inr(dec("50000")),
            dec("1.1"),
        )
        .is_err()
    );
    // Boundary values are legal.
    assert!(
        PositionIntent::new(
            instrument(),
            OrderSide::Buy,
            Quantity::from_u64(10),
            Money::inr(dec("50000")),
            dec("0.0"),
        )
        .is_ok()
    );
    assert!(
        PositionIntent::new(
            instrument(),
            OrderSide::Buy,
            Quantity::from_u64(10),
            Money::inr(dec("50000")),
            dec("1.0"),
        )
        .is_ok()
    );
}

#[test]
fn position_intent_accepts_valid_intent() {
    let intent = PositionIntent::new(
        instrument(),
        OrderSide::Sell,
        Quantity::from_u64(125),
        Money::inr(dec("50000")),
        dec("0.25"),
    )
    .unwrap();
    assert_eq!(intent.quantity, Quantity::from_u64(125));
    assert_eq!(intent.side, OrderSide::Sell);
    assert_eq!(intent.risk_cap, Money::inr(dec("50000")));
    assert_eq!(intent.max_fraction, dec("0.25"));
}

#[test]
fn position_intent_serde_roundtrip() {
    let intent = PositionIntent::new(
        instrument(),
        OrderSide::Buy,
        Quantity::from_u64(125),
        Money::inr(dec("50000")),
        dec("0.25"),
    )
    .unwrap();
    let json = serde_json::to_string(&intent).unwrap();
    let decoded: PositionIntent = serde_json::from_str(&json).unwrap();
    assert_eq!(intent, decoded);
}

#[test]
fn strategy_signal_try_new_and_with_generated_by() {
    let s = StrategySignal::try_new(
        OrderSide::Buy,
        SignalKind::Breakout,
        vec![LevelId(1)],
        dec("80"),
        instrument(),
        ts(),
    )
    .unwrap()
    .with_generated_by("custom_alpha");
    assert_eq!(s.generated_by.as_deref(), Some("custom_alpha"));
    let sig: Signal = s.into();
    assert_eq!(sig.generated_by, "custom_alpha");
}

#[test]
fn signal_try_new_validates_strength_and_generated_by() {
    assert!(
        Signal::try_new(
            instrument(),
            SignalDirection::Bullish,
            SignalHorizon::Swing,
            Timeframe::D1,
            dec("-0.01"),
            "alpha",
            ts(),
        )
        .is_err()
    );
    assert!(
        Signal::try_new(
            instrument(),
            SignalDirection::Bullish,
            SignalHorizon::Swing,
            Timeframe::D1,
            dec("1.01"),
            "alpha",
            ts(),
        )
        .is_err()
    );
    assert!(
        Signal::try_new(
            instrument(),
            SignalDirection::Bullish,
            SignalHorizon::Swing,
            Timeframe::D1,
            dec("0.5"),
            "   ",
            ts(),
        )
        .is_err()
    );
    let sig = Signal::try_new(
        instrument(),
        SignalDirection::Bullish,
        SignalHorizon::Swing,
        Timeframe::D1,
        dec("0.75"),
        "  alpha_v2  ",
        ts(),
    )
    .unwrap();
    assert_eq!(sig.generated_by, "alpha_v2");
    assert_eq!(sig.strength, dec("0.75"));
}

#[test]
fn stop_invalidation_mode_sweep_shield_validation() {
    assert!(StopInvalidationMode::sweep_shield(0).is_err());
    let mode = StopInvalidationMode::sweep_shield(3).unwrap();
    assert_eq!(
        mode,
        StopInvalidationMode::SweepShield { probation_bars: 3 }
    );
    assert_eq!(StopInvalidationMode::default(), StopInvalidationMode::Touch);
}

#[test]
fn partial_tranche_try_new_validation() {
    assert!(PartialTranche::try_new("  ", dec("0.5"), None).is_err());
    assert!(PartialTranche::try_new("E1", dec("0"), None).is_err());
    assert!(PartialTranche::try_new("E1", dec("1.1"), None).is_err());
    assert!(PartialTranche::try_new("T1", dec("0.5"), Some(dec("0"))).is_err());
    assert!(PartialTranche::try_new("T1", dec("0.5"), Some(dec("-1"))).is_err());

    let t = PartialTranche::try_new("  E1 ", dec("0.5"), None).unwrap();
    assert_eq!(t.label, "E1");
    assert_eq!(t.allocation_fraction, dec("0.5"));
    assert_eq!(t.r_multiple, None);
}

#[test]
fn partial_ladder_spec_validation_and_e1_e2_3r_5r_7r() {
    // Both empty rejected
    assert!(PartialLadderSpec::try_new(vec![], vec![]).is_err());

    // Entry sum > 1 rejected
    assert!(
        PartialLadderSpec::try_new(
            vec![
                PartialTranche::try_new("E1", dec("0.6"), None).unwrap(),
                PartialTranche::try_new("E2", dec("0.5"), None).unwrap(),
            ],
            vec![],
        )
        .is_err()
    );

    // Exit sum > 1 rejected
    assert!(
        PartialLadderSpec::try_new(
            vec![],
            vec![
                PartialTranche::try_new("T1", dec("0.6"), Some(dec("3"))).unwrap(),
                PartialTranche::try_new("T2", dec("0.5"), Some(dec("5"))).unwrap(),
            ],
        )
        .is_err()
    );

    // Non-strictly-increasing r_multiple rejected
    assert!(
        PartialLadderSpec::try_new(
            vec![],
            vec![
                PartialTranche::try_new("T1", dec("0.5"), Some(dec("3"))).unwrap(),
                PartialTranche::try_new("T2", dec("0.5"), Some(dec("3"))).unwrap(),
            ],
        )
        .is_err()
    );

    // Valid E1/E2 + 3R/5R/7R ladder
    let ladder = PartialLadderSpec::try_new(
        vec![
            PartialTranche::try_new("E1", dec("0.5"), None).unwrap(),
            PartialTranche::try_new("E2", dec("0.5"), None).unwrap(),
        ],
        vec![
            PartialTranche::try_new("T1", dec("0.3"), Some(dec("3"))).unwrap(),
            PartialTranche::try_new("T2", dec("0.4"), Some(dec("5"))).unwrap(),
            PartialTranche::try_new("T3", dec("0.3"), Some(dec("7"))).unwrap(),
        ],
    )
    .unwrap();
    assert_eq!(ladder.entry_tranches.len(), 2);
    assert_eq!(ladder.exit_tranches.len(), 3);
}

struct PureKernelSizer;

impl PositionSizer for PureKernelSizer {
    fn calculate_size(
        &self,
        request: &PositionSizingRequest,
    ) -> Result<PositionSizingResult, PortError> {
        calculate_position_size(request).map_err(|e| PortError::CalculationFailed(e.to_string()))
    }
}

#[test]
fn position_intent_builders_and_sizing_wiring() {
    let ladder = PartialLadderSpec::try_new(
        vec![PartialTranche::try_new("E1", dec("1.0"), None).unwrap()],
        vec![PartialTranche::try_new("T1", dec("1.0"), Some(dec("3"))).unwrap()],
    )
    .unwrap();

    let intent = PositionIntent::try_new(
        instrument(),
        OrderSide::Sell,
        Quantity::from_u64(50),
        Money::inr(dec("20000")),
        dec("0.20"),
    )
    .unwrap()
    .with_stop_invalidation(StopInvalidationMode::sweep_shield(2).unwrap())
    .with_stop_edge(StopEdgeKind::WholeZoneBackEdge)
    .with_partial_ladder(ladder.clone())
    .with_entry_price(Price::new(dec("2500")))
    .with_stop_loss(Price::new(dec("2550")));

    assert_eq!(
        intent.stop_invalidation,
        Some(StopInvalidationMode::SweepShield { probation_bars: 2 })
    );
    assert_eq!(intent.stop_edge, Some(StopEdgeKind::WholeZoneBackEdge));
    assert_eq!(intent.partial_ladder, Some(ladder));
    assert_eq!(intent.entry_price, Some(Price::new(dec("2500"))));
    assert_eq!(intent.stop_loss, Some(Price::new(dec("2550"))));

    let equity = Money::inr(dec("1000000"));
    let budget = RiskBudget::new(equity, dec("0.01"), Quantity::from_u64(1));
    let method = SizingMethod::FixedFractional {
        risk_pct: dec("0.01"),
    };
    let req = PositionSizingRequest::from_intent(
        &intent,
        Price::new(dec("2500")),
        equity,
        budget.clone(),
        method.clone(),
    );
    assert_eq!(req.side, PositionSide::Short);
    assert_eq!(req.stop_loss, Some(Price::new(dec("2550"))));
    assert_eq!(
        req.stop_invalidation,
        Some(StopInvalidationMode::SweepShield { probation_bars: 2 })
    );

    let sizer = PureKernelSizer;
    let res = sizer
        .calculate_size_for_intent(&intent, Price::new(dec("2500")), equity, budget, method)
        .unwrap();
    // Risk = 10000, stop dist = 50 => qty = 200
    assert_eq!(res.quantity, Quantity::from_u64(200));
}

#[test]
fn golden_json_roundtrip_stop_invalidation_ladder_and_intent() {
    let modes = [
        (StopInvalidationMode::Touch, r#"{"mode":"touch"}"#),
        (StopInvalidationMode::Close, r#"{"mode":"close"}"#),
        (
            StopInvalidationMode::SweepShield { probation_bars: 3 },
            r#"{"mode":"sweep_shield","probation_bars":3}"#,
        ),
    ];
    for (mode, expected_json) in modes {
        let json = serde_json::to_string(&mode).unwrap();
        assert_eq!(json, expected_json);
        let decoded: StopInvalidationMode = serde_json::from_str(&json).unwrap();
        assert_eq!(decoded, mode);
    }

    let ladder = PartialLadderSpec::try_new(
        vec![
            PartialTranche::try_new("E1", dec("0.5"), None).unwrap(),
            PartialTranche::try_new("E2", dec("0.5"), None).unwrap(),
        ],
        vec![
            PartialTranche::try_new("T1", dec("0.4"), Some(dec("3"))).unwrap(),
            PartialTranche::try_new("T2", dec("0.6"), Some(dec("5"))).unwrap(),
        ],
    )
    .unwrap();
    let ladder_json = serde_json::to_string(&ladder).unwrap();
    let decoded_ladder: PartialLadderSpec = serde_json::from_str(&ladder_json).unwrap();
    assert_eq!(decoded_ladder, ladder);

    let intent = PositionIntent::try_new(
        instrument(),
        OrderSide::Buy,
        Quantity::from_u64(100),
        Money::inr(dec("50000")),
        dec("0.25"),
    )
    .unwrap()
    .with_stop_invalidation(StopInvalidationMode::Close)
    .with_stop_edge(StopEdgeKind::ZoneOppositeEdge)
    .with_partial_ladder(ladder)
    .with_entry_price(Price::new(dec("1200")))
    .with_stop_loss(Price::new(dec("1150")));

    let intent_json = serde_json::to_string(&intent).unwrap();
    let decoded_intent: PositionIntent = serde_json::from_str(&intent_json).unwrap();
    assert_eq!(decoded_intent, intent);
}
