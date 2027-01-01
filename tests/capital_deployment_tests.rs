//! Capital deployment policy tests (gap 0026 item 2).
use proptest::prelude::*;
use rust_decimal::Decimal;
use serde_json::json;
use tantra_core::*;

fn policy(v: serde_json::Value) -> Result<CapitalDeploymentPolicy, serde_json::Error> {
    serde_json::from_value(v)
}

fn base() -> serde_json::Value {
    json!({"amount": {"amount":"10000","currency":"Inr"}, "cadence": {"kind": "weekly"}})
}

fn tier(metric: serde_json::Value, thr: &str, tranche: serde_json::Value) -> serde_json::Value {
    json!({"metric": metric, "threshold": thr, "tranche": tranche})
}

fn reserve_tr() -> serde_json::Value {
    json!({"kind": "reserve_pct", "pct": "50"})
}

fn vix() -> serde_json::Value {
    json!({"kind": "vix_level"})
}

#[test]
fn modes() {
    let sip = policy(json!({"base": base()})).unwrap();
    assert_eq!(sip.mode(), DeploymentMode::CalendarSip);
    let dip = policy(json!({"tiers": [tier(vix(), "20", reserve_tr())]})).unwrap();
    assert_eq!(dip.mode(), DeploymentMode::DipTriggered);
    let hy = policy(json!({"base": base(), "tiers": [tier(vix(), "20", reserve_tr())]})).unwrap();
    assert_eq!(hy.mode(), DeploymentMode::Hybrid);
    let j = serde_json::to_value(&hy).unwrap();
    assert_eq!(policy(j).unwrap(), hy);
}

#[test]
fn rejections() {
    assert!(policy(json!({})).is_err());
    assert!(policy(json!({"base": base(), "reserve": {"reserve_pct": "10"}, "x": 1})).is_err());
    assert!(
        policy(
            json!({"tiers": [tier(vix(), "20", reserve_tr())], "reserve": {"reserve_pct": "10"}})
        )
        .is_err()
    );
    assert!(
        policy(
            json!({"tiers": [tier(vix(), "20", json!({"kind":"base_multiple","multiple":"2"}))]})
        )
        .is_err()
    );
    let rsi = json!({"kind":"rsi_below","period":14});
    assert!(
        policy(json!({"base": base(), "tiers": [tier(rsi.clone(), "30", reserve_tr())]})).is_err()
    );
    assert!(
        policy(
            json!({"base": base(), "benchmark": {"exchange":"NSE","symbol":"NIFTY50"},
            "tiers": [tier(rsi.clone(), "30", reserve_tr())]})
        )
        .is_ok()
    );
    let mixed = policy(json!({"base": base(),
        "budget": {"min_cash_floor": {"amount":"5","currency":"Usd"}}}));
    assert!(
        mixed
            .unwrap_err()
            .to_string()
            .to_lowercase()
            .contains("currency")
    );
    let dup = json!({"tiers": [tier(vix(), "20", reserve_tr()), tier(vix(), "20", json!({"kind":"reserve_pct","pct":"10"}))]});
    assert!(policy(dup).is_err());
    let many: Vec<_> = (1..=17)
        .map(|i| tier(vix(), &i.to_string(), reserve_tr()))
        .collect();
    assert!(policy(json!({"tiers": many})).is_err());
    assert!(
        policy(json!({"tiers": [tier(rsi.clone(), "101", reserve_tr())], "benchmark": {"exchange":"NSE","symbol":"X"}}))
            .is_err()
    );
    assert!(policy(json!({"tiers": [tier(vix(), "0", reserve_tr())]})).is_err());
    assert!(
        policy(json!({"tiers": [tier(vix(), "20", json!({"kind":"reserve_pct","pct":"0"}))]}))
            .is_err()
    );
    let mut t = tier(vix(), "20", reserve_tr());
    t["min_incremental_drop_pct"] = json!("-1");
    assert!(policy(json!({"tiers": [t]})).is_err());
}

#[test]
fn tier_breach_inclusive() {
    let above: DipTriggerSpec = serde_json::from_value(tier(vix(), "20", reserve_tr())).unwrap();
    assert!(above.is_breached(Decimal::from(20)));
    assert!(above.is_breached(Decimal::from(21)));
    assert!(!above.is_breached(Decimal::from(19)));
    let below: DipTriggerSpec = serde_json::from_value(tier(
        json!({"kind":"rsi_below","period":14}),
        "30",
        reserve_tr(),
    ))
    .unwrap();
    assert!(below.is_breached(Decimal::from(30)));
    assert!(below.is_breached(Decimal::from(29)));
    assert!(!below.is_breached(Decimal::from(31)));
}

#[test]
fn weighting_models() {
    let ok = |v: serde_json::Value| serde_json::from_value::<WeightingModelSpec>(v);
    let tw = |a: &str, b: &str| {
        json!({"kind":"target_weights","weights":[
        {"instrument": {"exchange":"NSE","symbol":"AAA"}, "weight_pct": a}, {"instrument": {"exchange":"NSE","symbol":"BBB"}, "weight_pct": b}]})
    };
    let good = ok(tw("60", "40"));
    assert!(good.is_ok(), "{good:?}");
    assert!(ok(tw("60", "39.99")).is_err());
    assert!(
        ok(json!({"kind":"target_weights","weights":[
        {"instrument":{"exchange":"NSE","symbol":"AAA"},"weight_pct":"50"},{"instrument":{"exchange":"NSE","symbol":"AAA"},"weight_pct":"50"}]}))
        .is_err()
    );
    assert!(
        ok(json!({"kind":"factor_rank_top_n","factor":"momentum","top_n":0,"lookback_sessions":5}))
            .is_err()
    );
    for v in [
        json!({"kind":"equal_weight_lot_pool"}),
        json!({"kind":"index_constituent_weight","index":"NIFTY50"}),
        json!({"kind":"factor_rank_top_n","factor":"quality","top_n":5,"lookback_sessions":60}),
        tw("60", "40"),
    ] {
        let s = ok(v).unwrap();
        let back: WeightingModelSpec =
            serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        assert_eq!(back, s);
    }
}

proptest! {
    #[test]
    fn breach_matches_comparison(t in 0i64..=10000, o in 0i64..=10000) {
        let thr = Decimal::new(t, 2);
        let obs = Decimal::new(o, 2);
        let above: DipTriggerSpec = serde_json::from_value(
            tier(vix(), &thr.to_string(), reserve_tr())).unwrap_or_else(|_| {
            serde_json::from_value(tier(vix(), "1", reserve_tr())).unwrap()
        });
        if thr > Decimal::ZERO {
            prop_assert_eq!(above.is_breached(obs), obs >= thr);
        }
        let below: DipTriggerSpec = serde_json::from_value(
            tier(json!({"kind":"rsi_below","period":14}), &thr.to_string(), reserve_tr())).unwrap();
        prop_assert_eq!(below.is_breached(obs), obs <= thr);
    }
}

/// Review regressions: zero periods/lookbacks, VIX surge above 100%, weight overflow, and
/// standalone sub-struct validation.
#[test]
fn review_regressions() {
    let ok_tier = |metric: serde_json::Value, thr: &str| {
        serde_json::from_value::<DipTriggerSpec>(tier(metric, thr, reserve_tr()))
    };
    assert!(ok_tier(json!({"kind":"rsi_below","period":0}), "30").is_err());
    assert!(ok_tier(json!({"kind":"below_sma_pct","period":0}), "5").is_err());
    assert!(ok_tier(json!({"kind":"breadth_above_sma_pct","period":0}), "20").is_err());
    assert!(ok_tier(json!({"kind":"vix_surge_pct","lookback_sessions":0}), "20").is_err());
    assert!(
        ok_tier(
            json!({"kind":"benchmark_drawdown_pct","lookback_sessions":0}),
            "5"
        )
        .is_err()
    );
    assert!(ok_tier(json!({"kind":"universe_drawdown_pct"}), "5").is_ok());
    assert!(ok_tier(json!({"kind":"vix_surge_pct","lookback_sessions":5}), "150").is_ok());
    assert!(ok_tier(json!({"kind":"universe_drawdown_pct"}), "101").is_err());

    let overflow = json!({"kind":"target_weights","weights":[
        {"instrument":{"exchange":"NSE","symbol":"AAA"},"weight_pct":"79228162514264337593543950335"},
        {"instrument":{"exchange":"NSE","symbol":"BBB"},"weight_pct":"1"}]});
    assert!(serde_json::from_value::<WeightingModelSpec>(overflow).is_err());

    assert!(serde_json::from_value::<DryPowderReserve>(json!({"reserve_pct":"0"})).is_err());
    assert!(serde_json::from_value::<DryPowderReserve>(json!({"reserve_pct":"25"})).is_ok());
    assert!(
        serde_json::from_value::<TargetWeight>(
            json!({"instrument":{"exchange":"NSE","symbol":"AAA"},"weight_pct":"-5"})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<BaseContribution>(
            json!({"amount": {"amount":"0","currency":"Inr"}, "cadence": {"kind": "weekly"}})
        )
        .is_err()
    );
    assert!(serde_json::from_value::<BaseContribution>(base()).is_ok());
    assert!(
        serde_json::from_value::<DeploymentBudget>(
            json!({"max_deployment_per_month": {"amount":"0","currency":"Inr"}})
        )
        .is_err()
    );
}
