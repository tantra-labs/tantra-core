//! Canonical strongly-typed aggregate & entity identifiers.
//!
//! Promoted into the Shared Kernel (Tier 0) from the Domain Heart's
//! in-memory repository layer, so that every bounded context —
//! [`tantra-ledger`], [`tantra-risk`], [`tantra-market`], and
//! [`tantra-exec`] — shares identical, strongly-typed IDs instead of
//! redefining private stringly-typed duplicates (split-brain ubiquitous
//! language fix).
//!
//! [`tantra-ledger`]: ../../tantra-ledger/index.html
//! [`tantra-risk`]: ../../tantra-risk/index.html
//! [`tantra-market`]: ../../tantra-market/index.html
//! [`tantra-exec`]: ../../tantra-exec/index.html

use std::fmt;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;

/// Generates a canonical identifier value object: string-backed, ordered,
/// self-validating by construction (any owned string is a valid ID).
macro_rules! canonical_id {
    ($(#[$meta:meta])* $name:ident) => {
        canonical_id_base! {
            #[derive(JsonSchema)]
            $(#[$meta])*
            $name
        }
    };
}

/// Base of [`canonical_id!`] without an implied `JsonSchema` derive (callers add
/// their own derive or a manual impl).
macro_rules! canonical_id_base {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(
            Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub String);

        impl $name {
            /// Wrap a raw identifier string.
            #[must_use]
            pub fn new(id: impl Into<String>) -> Self {
                Self(id.into())
            }

            /// Borrow the raw identifier.
            #[must_use]
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl From<&str> for $name {
            fn from(s: &str) -> Self {
                Self(s.to_string())
            }
        }

        impl From<String> for $name {
            fn from(s: String) -> Self {
                Self(s)
            }
        }
    };
}

canonical_id_base! {
    /// Strongly-typed Algorithm Identifier (SEBI algo-trading registration).
    ///
    /// Every order request, decision, and audit event carries an `AlgoId` so
    /// the exchange's algo audit trail is preserved end to end.
    AlgoId
}

canonical_id! {
    /// Strongly-typed Trading Account Identifier.
    ///
    /// Identifies the trading account (live, paper, or backtest) an order,
    /// position, or ledger transaction belongs to.
    AccountId
}

canonical_id! {
    /// Strongly-typed FIFO tax-lot identifier (workspace gap 0014).
    ///
    /// Corporate-action derived lots extend the parent id as `{lot_id}:DM:{action_id}`.
    LotId
}

canonical_id! {
    /// Strongly-typed Ledger Transaction Identifier.
    ///
    /// Identifies one double-entry posting (or a balanced group of postings)
    /// in the general ledger journal.
    TransactionId
}

impl JsonSchema for AlgoId {
    fn is_referenceable() -> bool {
        false
    }

    fn schema_name() -> String {
        <String as JsonSchema>::schema_name()
    }

    fn json_schema(generator: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        <String as JsonSchema>::json_schema(generator)
    }
}

impl AlgoId {
    /// The SEBI algo-id format enforced by [`AlgoId::parse`]: 4 to 32 characters
    /// of ASCII letters, digits, `_` or `-`.
    ///
    /// Brokers and the workspace's golden vectors use dashed ids
    /// (`momentum-alpha-v1`), so the check bounds the id instead of forcing one
    /// spelling on every caller.
    pub const FORMAT: &'static str = "^[A-Za-z0-9_-]{4,32}$";

    /// Parse and validate a SEBI algo id against [`AlgoId::FORMAT`].
    ///
    /// [`AlgoId::new`] stays unchecked (wire/legacy callers); use this at trust
    /// boundaries.
    pub fn parse(raw: impl AsRef<str>) -> Result<Self, CoreError> {
        let raw = raw.as_ref();
        let valid = (4..=32).contains(&raw.len())
            && raw
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
        if valid {
            Ok(Self(raw.to_string()))
        } else {
            Err(CoreError::Validation(format!(
                "algo_id must match format {}, got {raw}",
                Self::FORMAT
            )))
        }
    }

    /// `true` when the identifier is the empty string.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl std::borrow::Borrow<str> for AlgoId {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl PartialEq<str> for AlgoId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<&str> for AlgoId {
    fn eq(&self, other: &&str) -> bool {
        self.0 == *other
    }
}

impl PartialEq<String> for AlgoId {
    fn eq(&self, other: &String) -> bool {
        &self.0 == other
    }
}

/// Strongly-typed Client Order Identifier.
///
/// The client-side correlation ID carried through the risk gate, execution
/// gateway, OMS, and ledger. It is always a UUID (deterministic UUIDv5 from
/// strategies, or minted at the adapter boundary; L0 never generates random
/// ids); non-UUID strings are rejected. Distinct from the broker-assigned
/// venue order id ([`crate::instrument::VenueOrderId`]). Serializes exactly
/// as a hyphenated UUID string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ClientOrderId(uuid::Uuid);

impl ClientOrderId {
    /// Wrap a UUID.
    #[must_use]
    pub const fn new(u: uuid::Uuid) -> Self {
        Self(u)
    }

    /// Wrap a UUID (alias of [`ClientOrderId::new`]).
    #[must_use]
    pub const fn from_uuid(u: uuid::Uuid) -> Self {
        Self(u)
    }

    /// The underlying UUID.
    #[must_use]
    pub const fn as_uuid(self) -> uuid::Uuid {
        self.0
    }

    /// `true` for the nil UUID.
    #[must_use]
    pub const fn is_nil(&self) -> bool {
        self.0.is_nil()
    }
}

impl JsonSchema for ClientOrderId {
    fn is_referenceable() -> bool {
        false
    }

    fn schema_name() -> String {
        <uuid::Uuid as JsonSchema>::schema_name()
    }

    fn json_schema(generator: &mut schemars::r#gen::SchemaGenerator) -> schemars::schema::Schema {
        <uuid::Uuid as JsonSchema>::json_schema(generator)
    }
}

impl fmt::Display for ClientOrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&self.0, f)
    }
}

impl std::str::FromStr for ClientOrderId {
    type Err = CoreError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        uuid::Uuid::parse_str(s)
            .map(Self)
            .map_err(|_| CoreError::InvalidClientOrderId(s.to_string()))
    }
}

impl From<uuid::Uuid> for ClientOrderId {
    fn from(u: uuid::Uuid) -> Self {
        Self(u)
    }
}

impl From<ClientOrderId> for uuid::Uuid {
    fn from(c: ClientOrderId) -> Self {
        c.0
    }
}

impl PartialEq<uuid::Uuid> for ClientOrderId {
    fn eq(&self, other: &uuid::Uuid) -> bool {
        self.0 == *other
    }
}

impl PartialEq<ClientOrderId> for uuid::Uuid {
    fn eq(&self, other: &ClientOrderId) -> bool {
        *self == other.0
    }
}
