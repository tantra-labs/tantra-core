//! Contract tests for the segregated sync ports (plan 0026 Phase 1.2).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, TimeZone, Utc};
use tantra_core::{
    Bar, BarRequest, Clock, ConnectorState, DepthLevel, Exchange, ExecutionPort, InstrumentId,
    MarketDataPort, ModifyRequest, OrderAck, OrderCorrelationPort, OrderRequest, PortError,
    PortErrorKind, PortResult, SessionStorePort, SubscriptionParams, SubscriptionPort, Tick,
    VenueOrderId,
};
use uuid::Uuid;

struct FixedClock(DateTime<Utc>);
impl Clock for FixedClock {
    fn now(&self) -> DateTime<Utc> {
        self.0
    }
}

#[derive(Default)]
struct MemSessions(Mutex<HashMap<(String, String), Vec<u8>>>);
impl SessionStorePort for MemSessions {
    fn load(&self, ns: &str, key: &str) -> PortResult<Option<Vec<u8>>> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .get(&(ns.into(), key.into()))
            .cloned())
    }
    fn save(&self, ns: &str, key: &str, payload: &[u8]) -> PortResult<()> {
        self.0
            .lock()
            .unwrap()
            .insert((ns.into(), key.into()), payload.to_vec());
        Ok(())
    }
    fn clear(&self, ns: &str, key: &str) -> PortResult<()> {
        self.0.lock().unwrap().remove(&(ns.into(), key.into()));
        Ok(())
    }
}

#[derive(Default)]
struct MemCorrelation(Mutex<HashMap<(String, String), Uuid>>);
impl OrderCorrelationPort for MemCorrelation {
    fn record(&self, account: &str, broker: &str, client: Uuid) -> PortResult<()> {
        self.0
            .lock()
            .unwrap()
            .insert((account.into(), broker.into()), client);
        Ok(())
    }
    fn resolve(&self, account: &str, broker: &str) -> PortResult<Option<Uuid>> {
        Ok(self
            .0
            .lock()
            .unwrap()
            .get(&(account.into(), broker.into()))
            .copied())
    }
    fn remove(&self, account: &str, broker: &str) -> PortResult<()> {
        self.0
            .lock()
            .unwrap()
            .remove(&(account.into(), broker.into()));
        Ok(())
    }
}

struct Down;
fn down<T>() -> PortResult<T> {
    Err(PortError::unavailable("x", "docs/gaps/0000"))
}
impl ExecutionPort for Down {
    fn submit(&self, _: &OrderRequest) -> PortResult<OrderAck> {
        down()
    }
    fn cancel(&self, _: &VenueOrderId) -> PortResult<()> {
        down()
    }
    fn modify(&self, _: &ModifyRequest) -> PortResult<OrderAck> {
        down()
    }
}
impl MarketDataPort for Down {
    fn read_bars(&self, _: &BarRequest) -> PortResult<Vec<Bar>> {
        down()
    }
    fn latest_quote(&self, _: &InstrumentId) -> PortResult<Tick> {
        down()
    }
    fn depth(&self, _: &InstrumentId) -> PortResult<Vec<DepthLevel>> {
        down()
    }
}
impl SubscriptionPort for Down {
    fn state(&self) -> ConnectorState {
        ConnectorState::Disconnected
    }
    fn subscribe(&self, _: &SubscriptionParams) -> PortResult<()> {
        down()
    }
}

fn assert_send_sync<T: Send + Sync + ?Sized>(_: &Arc<T>) {}

fn unavailable<T: std::fmt::Debug>(r: PortResult<T>) {
    assert_eq!(r.unwrap_err().kind(), PortErrorKind::Unavailable);
}

#[test]
fn all_ports_are_object_safe_send_sync() {
    let a: Arc<dyn Clock> = Arc::new(FixedClock(Utc::now()));
    let b: Arc<dyn SessionStorePort> = Arc::new(MemSessions::default());
    let c: Arc<dyn OrderCorrelationPort> = Arc::new(MemCorrelation::default());
    let d: Arc<dyn ExecutionPort> = Arc::new(Down);
    let e: Arc<dyn MarketDataPort> = Arc::new(Down);
    let f: Arc<dyn SubscriptionPort> = Arc::new(Down);
    assert_send_sync(&a);
    assert_send_sync(&b);
    assert_send_sync(&c);
    assert_send_sync(&d);
    assert_send_sync(&e);
    assert_send_sync(&f);
}

#[test]
fn clock_returns_fixed_instant() {
    let t = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    let c: Arc<dyn Clock> = Arc::new(FixedClock(t));
    assert_eq!(c.now(), t);
}

#[test]
fn session_store_round_trip_and_isolation() {
    let s: Arc<dyn SessionStorePort> = Arc::new(MemSessions::default());
    assert_eq!(s.load("a", "k").unwrap(), None);
    s.save("a", "k", b"one").unwrap();
    s.save("b", "k", b"two").unwrap();
    assert_eq!(s.load("a", "k").unwrap().as_deref(), Some(&b"one"[..]));
    assert_eq!(s.load("b", "k").unwrap().as_deref(), Some(&b"two"[..]));
    s.clear("a", "k").unwrap();
    assert_eq!(s.load("a", "k").unwrap(), None);
    assert_eq!(s.load("b", "k").unwrap().as_deref(), Some(&b"two"[..]));
    s.clear("a", "missing").unwrap();
}

#[test]
fn order_correlation_overwrite_remove_isolation() {
    let p: Arc<dyn OrderCorrelationPort> = Arc::new(MemCorrelation::default());
    let (u1, u2) = (Uuid::from_u128(1), Uuid::from_u128(2));
    assert_eq!(p.resolve("acc1", "B1").unwrap(), None);
    p.record("acc1", "B1", u1).unwrap();
    p.record("acc2", "B1", u2).unwrap();
    assert_eq!(p.resolve("acc1", "B1").unwrap(), Some(u1));
    assert_eq!(p.resolve("acc2", "B1").unwrap(), Some(u2));
    p.record("acc1", "B1", u2).unwrap();
    assert_eq!(p.resolve("acc1", "B1").unwrap(), Some(u2));
    p.remove("acc1", "B1").unwrap();
    assert_eq!(p.resolve("acc1", "B1").unwrap(), None);
    assert_eq!(p.resolve("acc2", "B1").unwrap(), Some(u2));
    p.remove("acc1", "absent").unwrap();
}

#[test]
fn execution_market_subscription_ports_report_unavailable() {
    let e: Arc<dyn ExecutionPort> = Arc::new(Down);
    let m: Arc<dyn MarketDataPort> = Arc::new(Down);
    let s: Arc<dyn SubscriptionPort> = Arc::new(Down);
    let id = InstrumentId::try_new(Exchange::Nse, "X").unwrap();
    unavailable(e.cancel(&VenueOrderId::new("1")));
    unavailable(m.latest_quote(&id));
    unavailable(m.depth(&id));
    assert_eq!(s.state(), ConnectorState::Disconnected);
}
