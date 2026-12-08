//! Tests for the verifiable research dossier contract (gap 0011).

use serde_json::{Value, json};
use tantra_core::ValidationBlock;
use tantra_core::schema::domain_schema;
use tantra_research::{
    PayoffCurveSpec, PortfolioImpactDelta, ResearchDossier, VerificationReceipt,
};

fn plan() -> Value {
    let raw = std::fs::read_to_string("schema/golden/trade_plan_long_signal_golden.json").unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn inr(a: &str) -> Value {
    json!({"amount": a, "currency": "Inr"})
}

fn receipt() -> Value {
    json!({
        "receipt_id": "00000000-0000-4000-8000-000000000002",
        "lakehouse_commit_sha": "abcdef1234567",
        "as_of_ist": "2026-11-27T15:30:00+05:30",
        "backtest_run_ids": ["bt-001"],
        "fee_schedule_id": "zerodha-2026-10",
        "status": "verified"
    })
}

fn impact() -> Value {
    json!({
        "total_equity_before": inr("1000000"),
        "total_equity_after": inr("1000000"),
        "hhi_before": "0.25", "hhi_after": "0.26",
        "effective_n_before": "4", "effective_n_after": "3.85",
        "max_single_weight_before": "0.4", "max_single_weight_after": "0.4",
        "sector_weights_before": [{"sector": "Information Technology", "weight": "0.4"}],
        "sector_weights_after": [{"sector": "Information Technology", "weight": "0.36"}],
        "marginal_correlations": [
            {"instrument": {"exchange": "NSE", "symbol": "RELIANCE"}, "correlation": "0.35"}
        ],
        "single_point_accumulation_flags": []
    })
}

fn dossier() -> Value {
    json!({
        "dossier_id": "00000000-0000-4000-8000-000000000001",
        "use_case": "capital_deployment",
        "question": "Where should I deploy 100000 INR?",
        "summary": "Add RELIANCE at 5 percent.",
        "portfolio_impact": impact(),
        "candidates": [{
            "plan": plan(),
            "rationale": "Momentum breakout",
            "target_weight": "0.05"
        }],
        "receipt": receipt()
    })
}

fn parse(v: Value) -> Result<ResearchDossier, serde_json::Error> {
    serde_json::from_value(v)
}

fn refused_check() -> Value {
    json!({
        "available_capital": inr("10000"),
        "required_premium_or_margin": inr("13000"),
        "round_trip_fees": inr("80"),
        "fee_drag_bps": "80",
        "max_loss": inr("13000"),
        "max_loss_pct_of_capital": "130",
        "breakeven_move_pct": "1.2",
        "iv_expected_move_1sigma_pct": "2.5",
        "theta_per_day": inr("-45"),
        "verdict": {"verdict": "refused", "reasons": [
            {"code": "margin_exceeds_capital", "detail": "x"}
        ]}
    })
}

#[test]
fn valid_dossier_round_trips() {
    let d = parse(dossier()).unwrap();
    assert!(d.is_actionable());
    assert!(d.portfolio_impact().unwrap().is_concentrating());
    assert_eq!(serde_json::to_value(&d).unwrap(), dossier());
}

#[test]
fn receipt_invariants() {
    let bad = |f: &dyn Fn(&mut Value)| {
        let mut r = receipt();
        f(&mut r);
        serde_json::from_value::<VerificationReceipt>(r).is_err()
    };
    assert!(serde_json::from_value::<VerificationReceipt>(receipt()).is_ok());
    // Verified with empty provenance.
    assert!(bad(&|r| r["backtest_run_ids"] = json!([])));
    // Verified with failing validation block.
    let block = ValidationBlock {
        dsr: None,
        pbo: None,
        walk_forward: None,
        holdout: None,
        monte_carlo: None,
        cost_stress: None,
        passed: false,
        warnings: vec!["x".into()],
    };
    let block_json = serde_json::to_value(&block).unwrap();
    assert!(bad(&|r| r["validation_block"] = block_json.clone()));
    // Non-IST offset.
    assert!(bad(&|r| r["as_of_ist"] = json!("2026-11-27T10:00:00+00:00")));
    // Bad SHA-256 hash.
    assert!(bad(&|r| r["decision_audit_hashes"] = json!(["abc"])));
    let good_hash = "a".repeat(64);
    assert!(!bad(
        &|r| r["decision_audit_hashes"] = json!([good_hash.clone()])
    ));
    // Uppercase / short commit sha.
    assert!(bad(&|r| r["lakehouse_commit_sha"] = json!("ABCDEF1234567")));
    assert!(bad(&|r| r["lakehouse_commit_sha"] = json!("abc")));
    // PartialUnavailable without capabilities.
    assert!(bad(&|r| r["status"] = json!("partial_unavailable")));
    assert!(!bad(&|r| {
        r["status"] = json!("partial_unavailable");
        r["unavailable_capabilities"] = json!(["options_chain"]);
    }));
    // Verified with unavailable capabilities.
    assert!(bad(&|r| r["unavailable_capabilities"] = json!(["x"])));
}

#[test]
fn dossier_invariants() {
    let bad = |f: &dyn Fn(&mut Value)| {
        let mut d = dossier();
        f(&mut d);
        parse(d).is_err()
    };
    assert!(bad(&|d| d["question"] = json!("  ")));
    assert!(bad(&|d| {
        d.as_object_mut().unwrap().remove("portfolio_impact");
    }));
    assert!(bad(&|d| d["use_case"] = json!("options_suitability")));
    assert!(bad(&|d| d["use_case"] = json!("recurring_savings_plan")));
    assert!(bad(&|d| {
        d["options_check"] = refused_check();
    }));
    assert!(bad(
        &|d| d["receipt"]["status"] = json!("unverified_rejected")
    ));
    assert!(bad(&|d| d["candidates"][0]["rationale"] = json!("")));
    assert!(bad(&|d| d["candidates"][0]["target_weight"] = json!("1.5")));
    assert!(bad(&|d| d["unexpected"] = json!(1)));
    // Refused options check with no candidates is fine.
    let mut d = dossier();
    d["options_check"] = refused_check();
    d["candidates"] = json!([]);
    assert!(parse(d).is_ok());
    // Options use case with refused verdict and candidates is rejected.
    let mut d = dossier();
    d["use_case"] = json!("options_suitability");
    d["options_check"] = refused_check();
    assert!(parse(d).is_err());
}

#[test]
fn impact_invariants() {
    let bad = |f: &dyn Fn(&mut Value)| {
        let mut i = impact();
        f(&mut i);
        serde_json::from_value::<PortfolioImpactDelta>(i).is_err()
    };
    assert!(!bad(&|_| {}));
    assert!(bad(&|i| i["hhi_after"] = json!("1.5")));
    assert!(bad(
        &|i| i["marginal_correlations"][0]["correlation"] = json!("1.2")
    ));
    assert!(bad(&|i| {
        i["sector_weights_after"] = json!([
            {"sector": "Information Technology", "weight": "0.2"},
            {"sector": "Information Technology", "weight": "0.1"}
        ]);
    }));
    assert!(bad(&|i| {
        i["single_point_accumulation_flags"] = json!([
            {"kind": "single_name", "subject": "X", "weight_after": "0.1", "limit": "0.2"}
        ]);
    }));
}

#[test]
fn payoff_invariants() {
    let pt = |p: &str, v: &str| json!({"underlying_price": p, "pnl": inr(v)});
    let ok = json!({"points": [pt("90", "-100"), pt("110", "100")], "max_loss": inr("100")});
    assert!(serde_json::from_value::<PayoffCurveSpec>(ok).is_ok());
    let unsorted = json!({"points": [pt("110", "100"), pt("90", "-100")]});
    assert!(serde_json::from_value::<PayoffCurveSpec>(unsorted).is_err());
    let single = json!({"points": [pt("90", "-100")]});
    assert!(serde_json::from_value::<PayoffCurveSpec>(single).is_err());
}

#[test]
fn schema_registers_new_types() {
    let research = tantra_research::schema::research_schema();
    let rdefs = &research["definitions"];
    for name in ["ResearchDossier", "VerificationReceipt"] {
        assert!(
            rdefs.get(name).is_some(),
            "missing research definition {name}"
        );
    }
    let schema = domain_schema();
    let defs = &schema["definitions"];
    for name in [
        "CashFlowSchedule",
        "OptionsCapitalCheck",
        "FeeEstimateRequest",
        "ValidationBlock",
    ] {
        assert!(defs.get(name).is_some(), "missing definition {name}");
    }
    assert_eq!(
        rdefs["ResearchDossier"]["additionalProperties"],
        json!(false)
    );
}
