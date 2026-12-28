use proptest::prelude::*;
use tantra_core::{Exchange, InstrumentId};

fn id(ex: Exchange, s: &str) -> InstrumentId {
    InstrumentId::try_new(ex, s).unwrap()
}

#[test]
fn nse_eq_strips_series() {
    assert_eq!(
        id(Exchange::Nse, "RELIANCE-EQ").canonical_listing(),
        id(Exchange::Nse, "RELIANCE")
    );
}

#[test]
fn bse_stays_bse_and_distinct_from_nse() {
    let b = id(Exchange::Bse, "RELIANCE-EQ").canonical_listing();
    let n = id(Exchange::Nse, "RELIANCE-EQ").canonical_listing();
    assert_eq!(b, id(Exchange::Bse, "RELIANCE"));
    assert_ne!(b, n);
}

#[test]
fn other_series_suffixes() {
    for sfx in ["-BE", "-BZ", "-SM"] {
        assert_eq!(
            id(Exchange::Nse, &format!("ABC{sfx}")).canonical_listing(),
            id(Exchange::Nse, "ABC")
        );
    }
}

#[test]
fn unchanged_cases() {
    for i in [
        id(Exchange::Nfo, "NIFTY-EQ"),
        id(Exchange::Nse, "NIFTY50-INDEX"),
        id(Exchange::Nse, "BAJAJ-AUTO"),
        id(Exchange::Nse, "MCDOWELL-N"),
        id(Exchange::Nse, "-EQ"),
    ] {
        assert_eq!(i.canonical_listing(), i);
        assert!(i.is_canonical_listing());
    }
}

#[test]
fn token_and_isin_preserved() {
    let i = id(Exchange::Nse, "SBIN-EQ")
        .with_token("3045")
        .with_isin("INE062A01020");
    let c = i.canonical_listing();
    assert_eq!(c.symbol(), "SBIN");
    assert_eq!(c.token(), Some("3045"));
    assert_eq!(c.isin(), Some("INE062A01020"));
}

#[test]
fn try_new_listing_normalizes() {
    assert_eq!(
        InstrumentId::try_new_listing(Exchange::Nse, " sbin-eq ").unwrap(),
        id(Exchange::Nse, "SBIN")
    );
}

proptest! {
    #[test]
    fn idempotent_and_exchange_preserved(
        stem in "[A-Z0-9&]{1,10}",
        sfx in prop::sample::select(vec!["", "-EQ", "-BE", "-BZ", "-SM"]),
        ex in prop::sample::select(vec![Exchange::Nse, Exchange::Bse, Exchange::Nfo, Exchange::Mcx, Exchange::Cds]),
    ) {
        let i = id(ex, &format!("{stem}{sfx}"));
        let c = i.canonical_listing();
        prop_assert_eq!(c.canonical_listing(), c.clone());
        prop_assert_eq!(c.exchange(), ex);
    }
}
