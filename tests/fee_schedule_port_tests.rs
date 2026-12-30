//! Tests for `FeeSchedulePort` and `FeeBreakdown` helpers (gap 0012).

use rust_decimal::Decimal;
use tantra_core::types::{Currency, Exchange};
use tantra_core::{
    CoreError, FeeBreakdown, FeeEstimateRequest, FeeProduct, FeeSchedulePort, InstrumentId,
    InstrumentKind, Money, OrderSide, PortResult, Price, Quantity,
};

/// Flat brokerage of INR 20; STT is 0.1% of turnover on sells only; GST is
/// 18% of brokerage.
struct FlatFees;

impl FeeSchedulePort for FlatFees {
    fn schedule_id(&self) -> &str {
        "flat-test"
    }

    fn estimate_order_fees(&self, r: &FeeEstimateRequest) -> PortResult<FeeBreakdown> {
        let turnover = r.price.value() * r.quantity.value();
        let stt = if r.side == OrderSide::Sell {
            turnover * Decimal::new(1, 3)
        } else {
            Decimal::ZERO
        };
        let brokerage = Decimal::from(20);
        let z = Money::zero(Currency::Inr);
        Ok(FeeBreakdown {
            brokerage: Money::inr(brokerage),
            stt: Money::inr(stt),
            exchange_charges: z,
            gst: Money::inr(brokerage * Decimal::new(18, 2)),
            stamp_duty: z,
            sebi_charges: z,
            dp_charges: z,
        })
    }
}

fn req(side: OrderSide) -> FeeEstimateRequest {
    FeeEstimateRequest {
        instrument: InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap(),
        instrument_kind: InstrumentKind::Equity,
        side,
        price: Price::try_new(Decimal::from(1000)).unwrap(),
        quantity: Quantity::try_new(Decimal::from(10)).unwrap(),
        product: FeeProduct::Delivery,
        commodity_class: None,
    }
}

#[test]
fn object_safe_and_round_trip_sums_both_legs() {
    let port: Box<dyn FeeSchedulePort> = Box::new(FlatFees);
    assert_eq!(port.schedule_id(), "flat-test");
    let rt = port
        .estimate_round_trip_fees(
            &req(OrderSide::Buy),
            Price::try_new(Decimal::from(1100)).unwrap(),
        )
        .unwrap();
    // Buy leg: no STT. Sell leg at 1100 * 10 = 11000 -> STT 11.
    assert_eq!(rt.brokerage.amount(), Decimal::from(40));
    assert_eq!(rt.stt.amount(), Decimal::from(11));
    assert_eq!(rt.gst.amount(), Decimal::new(72, 1));
}

#[test]
fn checked_add_currency_mismatch_and_zero() {
    let z = FeeBreakdown::zero(Currency::Inr);
    assert_eq!(z.total().unwrap().amount(), Decimal::ZERO);
    let usd = FeeBreakdown::zero(Currency::Usd);
    assert!(matches!(
        z.checked_add(&usd),
        Err(CoreError::CurrencyMismatch { .. })
    ));
    assert_eq!(z.checked_add(&z).unwrap(), z);
}
