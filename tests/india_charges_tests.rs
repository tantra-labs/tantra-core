//! Per-segment exchange turnover fee tables and statutory rates, relocated
//! from `tantra-ledger` (plan 0026 Phase 0.3, gap 0016).

use rust_decimal::Decimal;
use std::str::FromStr;
use tantra_core::Exchange;
use tantra_core::segments::{SegmentProduct, exchange_turnover_charge};
use tantra_core::statutory;

fn d(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

#[test]
fn nfo_futures_rate_matches_circular() {
    // 100,000 * 0.00183% = 1.83
    assert_eq!(
        exchange_turnover_charge(Exchange::Nfo, SegmentProduct::Futures, d("100000.00")),
        d("1.83")
    );
}

#[test]
fn nfo_options_rate_matches_circular() {
    // 100,000 * 0.03553% = 35.53
    assert_eq!(
        exchange_turnover_charge(Exchange::Nfo, SegmentProduct::Options, d("100000.00")),
        d("35.53")
    );
}

#[test]
fn mcx_futures_and_options_rates() {
    assert_eq!(
        exchange_turnover_charge(Exchange::Mcx, SegmentProduct::Futures, d("100000.00")),
        d("2.10")
    );
    assert_eq!(
        exchange_turnover_charge(Exchange::Mcx, SegmentProduct::Options, d("100000.00")),
        d("41.80")
    );
}

#[test]
fn cds_futures_and_options_rates() {
    assert_eq!(
        exchange_turnover_charge(Exchange::Cds, SegmentProduct::Futures, d("100000.00")),
        d("0.35")
    );
    assert_eq!(
        exchange_turnover_charge(Exchange::Cds, SegmentProduct::Options, d("100000.00")),
        d("31.10")
    );
}

#[test]
fn cash_segments_and_unknown_combinations_yield_zero() {
    assert_eq!(
        exchange_turnover_charge(Exchange::Nse, SegmentProduct::Futures, d("100000.00")),
        Decimal::ZERO
    );
    assert_eq!(
        exchange_turnover_charge(Exchange::Bse, SegmentProduct::Options, d("100000.00")),
        Decimal::ZERO
    );
}

#[test]
fn zero_turnover_yields_zero() {
    assert_eq!(
        exchange_turnover_charge(Exchange::Nfo, SegmentProduct::Futures, Decimal::ZERO),
        Decimal::ZERO
    );
}

#[test]
fn midpoint_rounding_is_banker() {
    // Pin a genuine banker's-rounding tie: 10,000 * 0.03553% = 3.5530 → 3.55
    // (round-half-to-even), not 3.56.
    assert_eq!(
        exchange_turnover_charge(Exchange::Nfo, SegmentProduct::Options, d("10000.00")),
        d("3.55")
    );
}

#[test]
fn statutory_rates_are_pinned() {
    assert_eq!(statutory::mcx_ctt_futures_sell_rate(), Decimal::new(1, 4));
    assert_eq!(statutory::mcx_ctt_options_sell_rate(), Decimal::new(5, 4));
    assert_eq!(statutory::mcx_stamp_futures_buy_rate(), Decimal::new(2, 5));
    assert_eq!(statutory::mcx_stamp_options_buy_rate(), Decimal::new(3, 5));
    assert_eq!(statutory::cds_stamp_buy_rate(), Decimal::new(1, 6));
    assert_eq!(statutory::sebi_turnover_fee_rate(), Decimal::new(1, 6));
}
