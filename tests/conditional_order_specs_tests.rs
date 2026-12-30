//! GTT / super / convert / margin DTOs and ports (core gap 0024).
use rust_decimal::Decimal;
use std::sync::Arc;
use tantra_core::*;

fn inst() -> InstrumentId {
    InstrumentId::try_new(Exchange::Nse, "RELIANCE").unwrap()
}
fn px(s: &str) -> Price {
    Price::from_rupees(s).unwrap()
}
fn qty(n: i64) -> Quantity {
    Quantity::try_new(Decimal::from(n)).unwrap()
}
fn leg(trigger: &str, side: OrderSide, q: i64) -> GttLeg {
    GttLeg {
        trigger_price: px(trigger),
        side,
        order_type: OrderType::Market,
        quantity: qty(q),
    }
}
fn gtt(kind: GttTriggerKind, legs: Vec<GttLeg>) -> Result<GttOrderSpec, CoreError> {
    GttOrderSpec::try_new(
        inst(),
        kind,
        legs,
        Product::Delivery,
        AlgoId::new("a1"),
        None,
    )
}

#[test]
fn gtt_single_and_oco() {
    assert!(gtt(GttTriggerKind::Single, vec![leg("100", OrderSide::Sell, 1)]).is_ok());
    assert!(gtt(GttTriggerKind::Single, vec![]).is_err());
    assert!(gtt(GttTriggerKind::Single, vec![leg("100", OrderSide::Sell, 0)]).is_err());
    let ok = vec![
        leg("90", OrderSide::Sell, 1),
        leg("110", OrderSide::Sell, 1),
    ];
    assert!(gtt(GttTriggerKind::Oco, ok).is_ok());
    assert!(gtt(GttTriggerKind::Oco, vec![leg("90", OrderSide::Sell, 1)]).is_err());
    let mixed = vec![leg("90", OrderSide::Sell, 1), leg("110", OrderSide::Buy, 1)];
    assert!(gtt(GttTriggerKind::Oco, mixed).is_err());
    let same = vec![leg("90", OrderSide::Sell, 1), leg("90", OrderSide::Sell, 1)];
    assert!(gtt(GttTriggerKind::Oco, same).is_err());
}

fn entry(side: OrderSide) -> OrderRequest {
    OrderRequest::with_id(
        ClientOrderId::from(uuid::Uuid::nil()),
        inst(),
        side,
        OrderType::Market,
        qty(1),
        AlgoId::new("a1"),
    )
}

#[test]
fn super_ordering() {
    assert!(SuperOrderSpec::try_new(entry(OrderSide::Buy), px("110"), px("90"), None).is_ok());
    assert!(SuperOrderSpec::try_new(entry(OrderSide::Buy), px("90"), px("110"), None).is_err());
    assert!(SuperOrderSpec::try_new(entry(OrderSide::Sell), px("90"), px("110"), None).is_ok());
    assert!(SuperOrderSpec::try_new(entry(OrderSide::Sell), px("110"), px("90"), None).is_err());
    let z = Some(Price::try_new(Decimal::ZERO).unwrap());
    assert!(SuperOrderSpec::try_new(entry(OrderSide::Buy), px("110"), px("90"), z).is_err());
}

#[test]
fn convert_validation() {
    let mk = |f, t, q| PositionConvertRequest::try_new(inst(), OrderSide::Buy, qty(q), f, t, None);
    assert!(mk(Product::Intraday, Product::Delivery, 1).is_ok());
    assert!(mk(Product::Delivery, Product::Delivery, 1).is_err());
    assert!(mk(Product::Intraday, Product::Delivery, 0).is_err());
}

#[test]
fn margin_roundtrip_and_smart() {
    let m = |n: i64| Money::inr(Decimal::new(n, 2));
    let b = MarginBreakdown {
        initial: m(100050),
        span: m(1),
        exposure: m(2),
        option_premium: m(3),
        hedge_benefit: m(4),
        final_required: m(5),
    };
    let j = serde_json::to_string(&b).unwrap();
    assert!(j.contains("\"1000.5"), "{j}");
    assert_eq!(serde_json::from_str::<MarginBreakdown>(&j).unwrap(), b);
    let s = SmartOrderSpec {
        client_order_id: ClientOrderId::from(uuid::Uuid::nil()),
        instrument: inst(),
        product: Product::Intraday,
        position_size: Decimal::new(-250, 1),
        order_type: OrderType::Market,
        tif: TimeInForce::Day,
        algo_id: AlgoId::new("a1"),
        client_id: None,
    };
    let j = serde_json::to_string(&s).unwrap();
    assert!(j.contains("\"-25"), "{j}");
    assert_eq!(serde_json::from_str::<SmartOrderSpec>(&j).unwrap(), s);
}

struct Stub;
impl MarginPort for Stub {
    fn order_margin(&self, _: &OrderRequest) -> PortResult<MarginBreakdown> {
        Err(PortError::unavailable("margin", "0024"))
    }
    fn basket_margin(&self, _: &[OrderRequest], _: bool) -> PortResult<MarginBreakdown> {
        Err(PortError::unavailable("margin", "0024"))
    }
}
impl GttPort for Stub {
    fn place_gtt(&self, _: &GttOrderSpec) -> PortResult<VenueOrderId> {
        Ok(VenueOrderId("G1".into()))
    }
    fn modify_gtt(&self, _: &VenueOrderId, _: &GttOrderSpec) -> PortResult<()> {
        Ok(())
    }
    fn cancel_gtt(&self, _: &VenueOrderId) -> PortResult<()> {
        Ok(())
    }
    fn list_gtt(&self) -> PortResult<Vec<GttOrder>> {
        Ok(vec![])
    }
}
impl AccountBookPort for Stub {
    fn convert_position(&self, _: &PositionConvertRequest) -> PortResult<()> {
        Ok(())
    }
}

#[test]
fn ports_are_object_safe() {
    let m: Arc<dyn MarginPort> = Arc::new(Stub);
    let g: Arc<dyn GttPort> = Arc::new(Stub);
    let a: Arc<dyn AccountBookPort> = Arc::new(Stub);
    assert!(m.order_margin(&entry(OrderSide::Buy)).is_err());
    assert_eq!(
        g.place_gtt(&gtt(GttTriggerKind::Single, vec![leg("1", OrderSide::Buy, 1)]).unwrap())
            .unwrap()
            .0,
        "G1"
    );
    assert!(g.list_gtt().unwrap().is_empty());
    let r = PositionConvertRequest::try_new(
        inst(),
        OrderSide::Buy,
        qty(1),
        Product::Intraday,
        Product::Delivery,
        None,
    )
    .unwrap();
    assert!(a.convert_position(&r).is_ok());
}
