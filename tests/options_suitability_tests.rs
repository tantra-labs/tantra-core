//! Tests for the options capital-suitability grammar (gap 0012).

use proptest::prelude::*;
use rust_decimal::Decimal;
use tantra_core::options_suitability::{fee_drag_bps, pct_of};
use tantra_core::types::Currency;
use tantra_core::{
    Money, OptionsCapitalCheck, OptionsCapitalCheckParts, SuitabilityReason, SuitabilityReasonCode,
    SuitabilityVerdict,
};

fn inr(n: i64) -> Money {
    Money::inr(Decimal::from(n))
}

fn reason(code: SuitabilityReasonCode) -> SuitabilityReason {
    SuitabilityReason {
        code,
        detail: "detail".into(),
    }
}

fn parts(required: i64, verdict: SuitabilityVerdict) -> OptionsCapitalCheckParts {
    OptionsCapitalCheckParts {
        available_capital: inr(10_000),
        required_premium_or_margin: inr(required),
        round_trip_fees: inr(80),
        fee_drag_bps: Decimal::from(80),
        max_loss: inr(5_000),
        max_loss_pct_of_capital: Decimal::from(50),
        breakeven_move_pct: Decimal::new(12, 1),
        iv_expected_move_1sigma_pct: Decimal::new(25, 1),
        theta_per_day: inr(-45),
        verdict,
        lot_size: None,
        lot_cost: None,
        span_margin: None,
        exposure_margin: None,
        spread_hedge_benefit: None,
    }
}

#[test]
fn valid_verdicts() {
    assert!(OptionsCapitalCheck::try_new(parts(5_000, SuitabilityVerdict::Suitable)).is_ok());
    let cond = SuitabilityVerdict::Conditional {
        warnings: vec![reason(SuitabilityReasonCode::ThetaDecayExcessive)],
    };
    assert!(OptionsCapitalCheck::try_new(parts(5_000, cond)).is_ok());
    let refused = SuitabilityVerdict::Refused {
        reasons: vec![reason(SuitabilityReasonCode::MarginExceedsCapital)],
    };
    let c = OptionsCapitalCheck::try_new(parts(13_000, refused)).unwrap();
    assert!(c.verdict().is_refused());
    assert!(!c.verdict().is_suitable());
}

#[test]
fn empty_reason_lists_rejected() {
    let r = SuitabilityVerdict::Refused { reasons: vec![] };
    assert!(OptionsCapitalCheck::try_new(parts(5_000, r)).is_err());
    let c = SuitabilityVerdict::Conditional { warnings: vec![] };
    assert!(OptionsCapitalCheck::try_new(parts(5_000, c)).is_err());
}

#[test]
fn over_capital_must_be_refused_with_capital_reason() {
    assert!(OptionsCapitalCheck::try_new(parts(13_000, SuitabilityVerdict::Suitable)).is_err());
    let wrong = SuitabilityVerdict::Refused {
        reasons: vec![reason(SuitabilityReasonCode::FeeDragExcessive)],
    };
    assert!(OptionsCapitalCheck::try_new(parts(13_000, wrong)).is_err());
}

#[test]
fn currency_mismatch_and_negative_rejected() {
    let mut p = parts(5_000, SuitabilityVerdict::Suitable);
    p.round_trip_fees = Money::new(Decimal::from(80), Currency::Usd);
    assert!(OptionsCapitalCheck::try_new(p).is_err());
    let mut p = parts(5_000, SuitabilityVerdict::Suitable);
    p.max_loss = inr(-1);
    assert!(OptionsCapitalCheck::try_new(p).is_err());
}

#[test]
fn ratio_helpers() {
    assert_eq!(
        fee_drag_bps(inr(80), inr(10_000)).unwrap(),
        Decimal::from(80)
    );
    assert_eq!(pct_of(inr(25), inr(200)).unwrap(), Decimal::new(125, 1));
    assert!(fee_drag_bps(inr(80), inr(0)).is_err());
    assert!(pct_of(inr(1), Money::new(Decimal::ONE, Currency::Usd)).is_err());
}

fn json() -> serde_json::Value {
    serde_json::json!({
        "available_capital": {"amount": "10000", "currency": "Inr"},
        "required_premium_or_margin": {"amount": "13000", "currency": "Inr"},
        "round_trip_fees": {"amount": "80", "currency": "Inr"},
        "fee_drag_bps": "80",
        "max_loss": {"amount": "13000", "currency": "Inr"},
        "max_loss_pct_of_capital": "130",
        "breakeven_move_pct": "1.2",
        "iv_expected_move_1sigma_pct": "2.5",
        "theta_per_day": {"amount": "-45", "currency": "Inr"},
        "verdict": {"verdict": "refused", "reasons": [
            {"code": "margin_exceeds_capital", "detail": "too big"}
        ]}
    })
}

#[test]
fn json_round_trip_and_rejections() {
    let c: OptionsCapitalCheck = serde_json::from_value(json()).unwrap();
    assert_eq!(serde_json::to_value(&c).unwrap(), json());

    let mut v = json();
    v["extra"] = serde_json::json!(1);
    assert!(serde_json::from_value::<OptionsCapitalCheck>(v).is_err());

    let mut v = json();
    v["verdict"] = serde_json::json!({"verdict": "suitable"});
    assert!(serde_json::from_value::<OptionsCapitalCheck>(v).is_err());
}

proptest! {
    #[test]
    fn fee_drag_matches_formula(fees in 0i64..1_000_000, notional in 1i64..1_000_000_000) {
        let got = fee_drag_bps(inr(fees), inr(notional)).unwrap();
        prop_assert!(got >= Decimal::ZERO);
        let expected = Decimal::from(fees) / Decimal::from(notional) * Decimal::from(10_000);
        prop_assert_eq!(got, expected);
    }
}

#[test]
fn verdict_standalone_deserialize_rejects_empty_lists() {
    use tantra_core::SuitabilityVerdict;
    assert!(
        serde_json::from_str::<SuitabilityVerdict>(r#"{"verdict":"refused","reasons":[]}"#)
            .is_err()
    );
    assert!(
        serde_json::from_str::<SuitabilityVerdict>(r#"{"verdict":"conditional","warnings":[]}"#)
            .is_err()
    );
    let ok: SuitabilityVerdict = serde_json::from_str(
        r#"{"verdict":"refused","reasons":[{"code":"margin_exceeds_capital","detail":"x"}]}"#,
    )
    .expect("valid");
    assert!(ok.is_refused());
}
