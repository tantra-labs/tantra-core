use std::collections::HashMap;
use std::net::{IpAddr, Ipv4Addr};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{TimeDelta, Utc};
use static_assertions::assert_obj_safe;
use tantra_core::{
    EgressCheck, EgressConfig, EgressError, HolderId, LeaseError, LeaseGrant, PortError,
    SecretString, SessionKey, SessionLease, run_session_lease_contract,
};

assert_obj_safe!(SessionLease, EgressCheck);

#[test]
fn session_key_and_holder_id_validation() {
    let key = SessionKey::try_new("zerodha", "api_key-01").expect("valid session key");
    assert_eq!(key.broker, "zerodha");
    assert_eq!(key.api_key_id, "api_key-01");

    let holder = HolderId::try_new("exec-node_1").expect("valid holder id");
    assert_eq!(holder.as_str(), "exec-node_1");
    assert_eq!(holder.to_string(), "exec-node_1");

    for bad in [
        "",
        "   ",
        " zerodha",
        "zerodha ",
        "zero dha",
        "zero\ndha",
        "zérødha",
    ] {
        assert!(
            matches!(
                SessionKey::try_new(bad, "key1"),
                Err(LeaseError::InvalidInput(_))
            ),
            "expected InvalidInput for broker={bad:?}"
        );
        assert!(
            matches!(
                SessionKey::try_new("zerodha", bad),
                Err(LeaseError::InvalidInput(_))
            ),
            "expected InvalidInput for api_key_id={bad:?}"
        );
        assert!(
            matches!(HolderId::try_new(bad), Err(LeaseError::InvalidInput(_))),
            "expected InvalidInput for holder_id={bad:?}"
        );
    }
}

#[test]
fn lease_grant_ordering_and_expiry() {
    let t0 = Utc::now();
    let t1 = t0 + TimeDelta::seconds(30);
    let t2 = t0 + TimeDelta::seconds(60);

    let g1 = LeaseGrant {
        epoch: 1,
        expires_at: t2,
    };
    let g2 = LeaseGrant {
        epoch: 2,
        expires_at: t1,
    };
    let g2_later = LeaseGrant {
        epoch: 2,
        expires_at: t2,
    };

    assert!(
        g1 < g2,
        "higher epoch must sort greater regardless of expires_at"
    );
    assert!(g2 < g2_later, "same epoch sorts by expires_at");

    assert!(!g2.is_expired_at(t0));
    assert!(g2.is_expired_at(t1), "exact expires_at instant is expired");
    assert!(g2.is_expired_at(t2));
}

#[test]
fn egress_config_validation_and_debug_redaction() {
    for scheme in ["http://", "https://", "socks5://"] {
        let cfg = EgressConfig {
            bind_addr: Some(IpAddr::V4(Ipv4Addr::new(10, 0, 0, 2))),
            proxy_url: Some(SecretString::new(format!(
                "{scheme}user:supersecret@proxy.internal:8080"
            ))),
            no_proxy: vec!["localhost".to_owned(), "127.0.0.1".to_owned()],
        };
        assert!(cfg.validate().is_ok(), "scheme {scheme} should be valid");

        let debug_str = format!("{cfg:?}");
        assert!(
            !debug_str.contains("supersecret"),
            "Debug output leaked proxy password: {debug_str}"
        );
        assert!(
            !debug_str.contains("proxy.internal"),
            "Debug output leaked proxy host: {debug_str}"
        );
        assert!(
            debug_str.contains("[REDACTED]"),
            "Debug output should contain [REDACTED]: {debug_str}"
        );
    }

    assert!(EgressConfig::default().validate().is_ok());

    let invalid_cases = [
        EgressConfig {
            proxy_url: Some(SecretString::new("")),
            ..Default::default()
        },
        EgressConfig {
            proxy_url: Some(SecretString::new("   ")),
            ..Default::default()
        },
        EgressConfig {
            proxy_url: Some(SecretString::new("ftp://proxy.internal:21")),
            ..Default::default()
        },
        EgressConfig {
            proxy_url: Some(SecretString::new("proxy.internal:8080")),
            ..Default::default()
        },
        EgressConfig {
            proxy_url: Some(SecretString::new("https://")),
            ..Default::default()
        },
        EgressConfig {
            proxy_url: Some(SecretString::new("https://proxy.internal:8080 bad")),
            ..Default::default()
        },
        EgressConfig {
            no_proxy: vec!["localhost".to_owned(), "  ".to_owned()],
            ..Default::default()
        },
    ];

    for cfg in invalid_cases {
        assert!(
            matches!(cfg.validate(), Err(EgressError::InvalidConfig(_))),
            "expected InvalidConfig for {cfg:?}"
        );
    }
}

#[test]
fn port_error_unavailable_maps_to_lease_and_egress_errors() {
    let port_err = PortError::unavailable("session_lease", "docs/gaps/0028.md");
    let lease_err: LeaseError = port_err.clone().into();
    assert_eq!(lease_err, LeaseError::Unavailable(port_err.clone()));

    let egress_err: EgressError = port_err.clone().into();
    assert_eq!(egress_err, EgressError::Unavailable(port_err));
}

struct InMemoryLeaseEntry {
    holder: HolderId,
    grant: LeaseGrant,
}

struct InMemoryLease {
    now: Arc<Mutex<chrono::DateTime<Utc>>>,
    state: Mutex<(u64, HashMap<SessionKey, InMemoryLeaseEntry>)>,
}

impl SessionLease for InMemoryLease {
    fn acquire(
        &self,
        key: &SessionKey,
        holder: &HolderId,
        ttl: Duration,
    ) -> Result<LeaseGrant, LeaseError> {
        let now = *self.now.lock().expect("clock lock");
        let delta =
            TimeDelta::from_std(ttl).map_err(|e| LeaseError::InvalidInput(e.to_string()))?;
        let mut guard = self.state.lock().expect("state lock");
        let (next_epoch, map) = &mut *guard;

        if let Some(existing) = map.get(key)
            && !existing.grant.is_expired_at(now)
            && &existing.holder != holder
        {
            return Err(LeaseError::HeldByOther {
                holder: existing.holder.clone(),
                until: existing.grant.expires_at,
            });
        }

        *next_epoch += 1;
        let grant = LeaseGrant {
            epoch: *next_epoch,
            expires_at: now + delta,
        };
        map.insert(
            key.clone(),
            InMemoryLeaseEntry {
                holder: holder.clone(),
                grant,
            },
        );
        Ok(grant)
    }

    fn renew(
        &self,
        key: &SessionKey,
        grant: &LeaseGrant,
        ttl: Duration,
    ) -> Result<LeaseGrant, LeaseError> {
        let now = *self.now.lock().expect("clock lock");
        let delta =
            TimeDelta::from_std(ttl).map_err(|e| LeaseError::InvalidInput(e.to_string()))?;
        let mut guard = self.state.lock().expect("state lock");
        let existing = guard.1.get_mut(key).ok_or(LeaseError::Expired)?;
        if existing.grant != *grant || existing.grant.is_expired_at(now) {
            return Err(LeaseError::Expired);
        }
        existing.grant.expires_at = now + delta;
        Ok(existing.grant)
    }

    fn release(&self, key: &SessionKey, grant: &LeaseGrant) -> Result<(), LeaseError> {
        let mut guard = self.state.lock().expect("state lock");
        if let Some(existing) = guard.1.get(key)
            && existing.grant == *grant
        {
            guard.1.remove(key);
            return Ok(());
        }
        Err(LeaseError::Expired)
    }
}

#[test]
fn session_lease_contract_passes_with_in_memory_store() {
    let clock = Arc::new(Mutex::new(Utc::now()));
    let lease = InMemoryLease {
        now: Arc::clone(&clock),
        state: Mutex::new((0, HashMap::new())),
    };

    run_session_lease_contract(&lease, &|d| {
        let mut now = clock.lock().expect("clock lock");
        *now += TimeDelta::from_std(d).expect("valid duration");
    });
}
