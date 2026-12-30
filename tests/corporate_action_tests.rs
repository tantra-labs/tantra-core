//! CorporateAction wire shape tests.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use tantra_core::{AccountId, CorporateAction, Exchange, InstrumentId, Money, Quantity};

fn d() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 4).unwrap()
}

fn id(s: &str) -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, s).unwrap()
}

#[test]
fn every_variant_round_trips_externally_tagged() {
    let actions = vec![
        (
            "Split",
            CorporateAction::Split {
                instrument: id("A"),
                ratio_numerator: 2,
                ratio_denominator: 1,
                ex_date: d(),
            },
        ),
        (
            "Bonus",
            CorporateAction::Bonus {
                instrument: id("A"),
                ratio_numerator: 1,
                ratio_denominator: 1,
                ex_date: d(),
            },
        ),
        (
            "Dividend",
            CorporateAction::Dividend {
                instrument: id("A"),
                amount_per_share: Money::inr(Decimal::new(5, 0)),
                ex_date: d(),
                record_date: d(),
                payment_date: d(),
            },
        ),
        (
            "Demerger",
            CorporateAction::Demerger {
                instrument: id("A"),
                new_instrument: id("B"),
                allocation_numerator: 1,
                allocation_denominator: 1,
                cost_basis_allocation_pct: Decimal::new(25, 0),
                ex_date: d(),
            },
        ),
        (
            "Allotment",
            CorporateAction::Allotment {
                account: AccountId::from("acc"),
                instrument: id("A"),
                quantity: Quantity::try_new(Decimal::new(10, 0)).unwrap(),
                ex_date: d(),
            },
        ),
    ];
    for (tag, a) in actions {
        let v = serde_json::to_value(&a).unwrap();
        assert!(v.get(tag).is_some(), "{tag}: {v}");
        let back: CorporateAction = serde_json::from_value(v).unwrap();
        assert_eq!(back, a);
        assert_eq!(a.instrument(), &id("A"));
        assert_eq!(a.ex_date(), d());
    }
}
