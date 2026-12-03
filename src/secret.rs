//! Secret value object shared by every bounded context that handles broker
//! credentials, session tokens, or API keys (root gap 0011,
//! `.agents/rules/security-and-secrets.md` §3.3).
//!
//! [`SecretString`] never prints its contents (`Debug`/`Display` render
//! `[REDACTED]`), deliberately does **not** implement `serde::Serialize` (a
//! secret reaches a wire or a file only through an explicit
//! [`SecretString::expose_secret`] call at the storage/transport boundary), and
//! wipes its heap buffer on drop via [`zeroize`].

use std::fmt;

use serde::{Deserialize, Deserializer};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

/// Redaction marker printed in place of a secret.
pub const REDACTED: &str = "[REDACTED]";

/// A string secret with redacted formatting and zeroize-on-drop storage.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct SecretString(Zeroizing<String>);

impl SecretString {
    /// Wrap a secret value.
    pub fn new(value: impl Into<String>) -> Self {
        Self(Zeroizing::new(value.into()))
    }

    /// Borrow the secret value. Call only at the boundary that must send or
    /// store it (an HTTP header, a login payload, an encrypted file).
    pub fn expose_secret(&self) -> &str {
        self.0.as_str()
    }

    /// True when no secret is set.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

impl fmt::Display for SecretString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(REDACTED)
    }
}

impl From<String> for SecretString {
    fn from(value: String) -> Self {
        Self::new(value)
    }
}

impl From<&str> for SecretString {
    fn from(value: &str) -> Self {
        Self::new(value)
    }
}

impl<'de> Deserialize<'de> for SecretString {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::new)
    }
}

impl Zeroize for SecretString {
    fn zeroize(&mut self) {
        self.0.zeroize();
    }
}

impl ZeroizeOnDrop for SecretString {}
