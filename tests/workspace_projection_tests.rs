//! WorkspaceProjection, UniverseExpr, and ScreenerQuerySpec contract tests (gap 0027).

use proptest::prelude::*;
use rust_decimal::Decimal;
use serde_json::{Value, json};
use tantra_core::{
    CenterLayoutMode, MAX_UNIVERSE_EXPR_DEPTH, RightColumnMode, RightFocusPolicy, UniverseExpr,
    WorkspaceProjection,
};

#[test]
fn workspace_projection_defaults_and_round_trip() {
    let v = json!({
        "projection_id": "proj-1",
        "turn_id": "turn-42",
        "center_layout": "tabs",
        "center_panes": [{
            "pane_id": "screener-1",
            "title": "Midcap & Finance 52W-Low Losers",
            "native_hydration": {
                "panel": "screener",
                "query": {
                    "universe": {
                        "kind": "or",
                        "value": [
                            {"kind": "index", "value": "NIFTYMIDCAP150"},
                            {"kind": "market_cap", "value": "mid"},
                            {"kind": "sector", "value": "Financial Services"}
                        ]
                    },
                    "filters": [
                        {"field": "return_1w", "op": "lt", "value": "0"},
                        {"field": "pct_from_52w_low", "op": "lte", "value": "10"}
                    ],
                    "sort_by": "pct_from_52w_low",
                    "sort_desc": false,
                    "limit": 50
                },
                "preload_artifact_id": "art-scan-1"
            },
            "provenance": {
                "source": "tantra-runtime",
                "quality": "live",
                "as_of": "2027-01-01T10:00:00Z"
            }
        }],
        "right_mode": "expanded_inspector",
        "right_focus": "activate_tab",
        "right_inspector": {
            "tabs": [{
                "tab_id": "tab-screen",
                "kind": "screen_results",
                "title": "Screen Results",
                "artifact_id": "art-scan-1",
                "provenance": {
                    "source": "tantra-runtime",
                    "quality": "live",
                    "as_of": "2027-01-01T10:00:00Z"
                }
            }],
            "active_tab_id": "tab-screen"
        },
        "provenance": {
            "source": "tantra-agent",
            "quality": "live",
            "as_of": "2027-01-01T10:00:00Z"
        }
    });

    let p: WorkspaceProjection = serde_json::from_value(v.clone()).unwrap();
    assert_eq!(serde_json::to_value(&p).unwrap(), v);
    assert_eq!(p.center_layout(), CenterLayoutMode::Tabs);
    assert_eq!(p.right_mode(), RightColumnMode::ExpandedInspector);
    assert_eq!(p.right_focus(), RightFocusPolicy::ActivateTab);
}

#[test]
fn right_column_defaults_to_collapsed_and_preserve_collapsed() {
    let v = json!({
        "projection_id": "proj-2",
        "center_panes": [{
            "pane_id": "p1",
            "title": "Hedge Payoff",
            "artifact_id": "art-1",
            "provenance": {
                "source": "tantra-market",
                "quality": "live",
                "as_of": "2027-01-01T10:00:00Z"
            }
        }],
        "provenance": {
            "source": "tantra-agent",
            "quality": "live",
            "as_of": "2027-01-01T10:00:00Z"
        }
    });
    let p: WorkspaceProjection = serde_json::from_value(v).unwrap();
    assert_eq!(p.right_mode(), RightColumnMode::Collapsed);
    assert_eq!(p.right_focus(), RightFocusPolicy::PreserveCollapsed);
}

#[test]
fn rejects_invalid_projection_and_universe_expr() {
    let mut expr = UniverseExpr::Index("nifty50".parse().unwrap());
    for _ in 0..MAX_UNIVERSE_EXPR_DEPTH {
        expr = UniverseExpr::Or(vec![expr]);
    }
    assert!(expr.validate().is_err());

    let empty_and: Value = json!({"kind": "and", "value": []});
    let u: UniverseExpr = serde_json::from_value(empty_and).unwrap();
    assert!(u.validate().is_err());

    let bad_pane = json!({
        "projection_id": "proj-bad",
        "center_panes": [{
            "pane_id": "p1",
            "title": "Empty",
            "provenance": {
                "source": "tantra-agent",
                "quality": "live",
                "as_of": "2027-01-01T10:00:00Z"
            }
        }],
        "provenance": {
            "source": "tantra-agent",
            "quality": "live",
            "as_of": "2027-01-01T10:00:00Z"
        }
    });
    assert!(serde_json::from_value::<WorkspaceProjection>(bad_pane).is_err());
}

proptest! {
    #[test]
    fn screener_filter_decimal_round_trips(mant in any::<i64>(), scale in 0u32..=12) {
        let d = Decimal::new(mant, scale).normalize();
        let val = if d.is_zero() { Decimal::ZERO } else { d };
        let j = json!({
            "filters": [{
                "field": "return_1w",
                "op": "lt",
                "value": val.to_string()
            }]
        });
        let q: tantra_core::ScreenerQuerySpec = serde_json::from_value(j).unwrap();
        prop_assert_eq!(q.filters()[0].value(), val);
    }
}
