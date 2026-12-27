//! Single-session lease contracts and value objects (Plan 0028 Phase A).
//!
//! Ensures at most one active broker session per `(broker, api_key_id)` at a
//! time using fencing-token epochs (`LeaseGrant::epoch`). `tantra-core` owns
//! only the pure value objects, port trait, error enum, and a reusable
//! conformance contract helper; concrete lease stores live in `tantra-exec`.

use core::time::Duration;
use std::fmt;

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::ports::PortError;

fn validate_identifier(field: &str, value: String) -> Result<String, LeaseError> {
    if value.is_empty() {
        return Err(LeaseError::InvalidInput(format!(
            "{field} must not be empty"
        )));
    }
    if value.trim().len() != value.len() {
        return Err(LeaseError::InvalidInput(format!(
            "{field} must not have leading or trailing whitespace"
        )));
    }
    if !value.is_ascii()
        || value
            .bytes()
            .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
    {
        return Err(LeaseError::InvalidInput(format!(
            "{field} must be a non-whitespace ASCII identifier"
        )));
    }
    Ok(value)
}

/// Identifies a broker API session slot without ever holding the raw secret.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub struct SessionKey {
    /// Broker identifier (e.g. `"zerodha"`, `"dhan"`).
    pub broker: String,
    /// Non-secret identifier for the API key (never the raw key or secret).
    pub api_key_id: String,
}

impl SessionKey {
    /// Construct a validated [`SessionKey`] from non-empty trimmed ASCII identifiers.
    pub fn try_new(
        broker: impl Into<String>,
        api_key_id: impl Into<String>,
    ) -> Result<Self, LeaseError> {
        let broker = validate_identifier("broker", broker.into())?;
        let api_key_id = validate_identifier("api_key_id", api_key_id.into())?;
        Ok(Self { broker, api_key_id })
    }
}

/// Validated non-empty identifier for a lease holder (e.g. node or process ID).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct HolderId(String);

impl HolderId {
    /// Construct a validated [`HolderId`] from a non-empty trimmed ASCII identifier.
    pub fn try_new(id: impl Into<String>) -> Result<Self, LeaseError> {
        validate_identifier("holder_id", id.into()).map(Self)
    }

    /// Borrow the underlying holder identifier string.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for HolderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Fencing-token lease grant issued by a [`SessionLease`] coordinator.
///
/// Ordered lexicographically by `(epoch, expires_at)` so higher fencing epochs
/// always sort greater than earlier ones.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
pub struct LeaseGrant {
    /// Monotonically increasing fencing epoch for this session key.
    pub epoch: u64,
    /// UTC instant at which the lease expires unless renewed.
    pub expires_at: DateTime<Utc>,
}

impl LeaseGrant {
    /// Returns `true` if the lease has expired at or after `expires_at`.
    #[must_use]
    pub fn is_expired_at(&self, now: DateTime<Utc>) -> bool {
        now >= self.expires_at
    }
}

/// Errors returned by [`SessionLease`] operations and value-object constructors.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum LeaseError {
    /// Invalid key, holder identifier, or TTL.
    #[error("invalid lease input: {0}")]
    InvalidInput(String),
    /// The session key is currently leased to a different holder.
    #[error("lease held by {holder} until {until}")]
    HeldByOther {
        /// Current lease holder.
        holder: HolderId,
        /// Expiry time of the active lease.
        until: DateTime<Utc>,
    },
    /// The presented grant has expired or been superseded.
    #[error("lease expired")]
    Expired,
    /// The backing lease coordinator is unavailable.
    #[error("lease service unavailable: {0}")]
    Unavailable(#[from] PortError),
}

/// Hexagonal port for exclusive single-session lease coordination.
///
/// `renew` accepts `ttl` explicitly so [`LeaseGrant`] remains minimal and
/// stateless.
pub trait SessionLease: Send + Sync {
    /// Acquire an exclusive lease for `key` on behalf of `holder` for `ttl`.
    fn acquire(
        &self,
        key: &SessionKey,
        holder: &HolderId,
        ttl: Duration,
    ) -> Result<LeaseGrant, LeaseError>;

    /// Extend an existing lease `grant` for `key` by `ttl`.
    fn renew(
        &self,
        key: &SessionKey,
        grant: &LeaseGrant,
        ttl: Duration,
    ) -> Result<LeaseGrant, LeaseError>;

    /// Release an active lease `grant` for `key`.
    fn release(&self, key: &SessionKey, grant: &LeaseGrant) -> Result<(), LeaseError>;
}

/// Reusable conformance suite for any [`SessionLease`] implementation.
///
/// Verifies exclusive acquisition, `HeldByOther` rejection, renewal, explicit
/// release with monotonic epoch fencing, and TTL expiry takeover using an
/// injected `advance_clock` callback.
pub fn run_session_lease_contract(lease: &dyn SessionLease, advance_clock: &dyn Fn(Duration)) {
    let key = SessionKey::try_new("zerodha", "contract-key-1").expect("valid session key");
    let holder_a = HolderId::try_new("node-alpha").expect("valid holder A");
    let holder_b = HolderId::try_new("node-beta").expect("valid holder B");

    let ttl_30 = Duration::from_secs(30);
    let ttl_10 = Duration::from_secs(10);

    // 1. Acquire succeeds for holder A.
    let grant_a1 = lease
        .acquire(&key, &holder_a, ttl_30)
        .expect("initial acquire by holder A must succeed");

    // 2. Holder B cannot acquire while holder A holds the active lease.
    let conflict = lease.acquire(&key, &holder_b, ttl_30);
    match conflict {
        Err(LeaseError::HeldByOther { holder, .. }) => {
            assert_eq!(holder, holder_a, "HeldByOther must report holder A");
        }
        other => panic!("expected HeldByOther for holder B, got {other:?}"),
    }

    // 3. Holder A can renew its active lease.
    let grant_a2 = lease
        .renew(&key, &grant_a1, ttl_30)
        .expect("renew by holder A must succeed");
    assert!(
        grant_a2.epoch >= grant_a1.epoch,
        "renewed epoch must be monotonic"
    );
    assert!(
        grant_a2.expires_at >= grant_a1.expires_at,
        "renewed expires_at must not move backwards"
    );

    // 4. Release allows holder B to acquire with a strictly higher fencing epoch.
    lease
        .release(&key, &grant_a2)
        .expect("release by holder A must succeed");
    let grant_b1 = lease
        .acquire(&key, &holder_b, ttl_10)
        .expect("acquire by holder B after release must succeed");
    assert!(
        grant_b1.epoch > grant_a2.epoch,
        "new holder epoch ({}) must exceed previous epoch ({})",
        grant_b1.epoch,
        grant_a2.epoch
    );

    // 5. Advancing past TTL expires holder B's lease and allows holder A to take over.
    advance_clock(Duration::from_secs(11));
    assert_eq!(
        lease.renew(&key, &grant_b1, ttl_10),
        Err(LeaseError::Expired),
        "renewing an expired lease must fail with LeaseError::Expired"
    );
    let grant_a3 = lease
        .acquire(&key, &holder_a, ttl_30)
        .expect("acquire by holder A after expiry must succeed");
    assert!(
        grant_a3.epoch > grant_b1.epoch,
        "takeover epoch ({}) must exceed expired epoch ({})",
        grant_a3.epoch,
        grant_b1.epoch
    );

    lease
        .release(&key, &grant_a3)
        .expect("final cleanup release must succeed");
}
