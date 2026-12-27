//! Egress configuration and IP-verification port contracts (Plan 0028 Phase A).
//!
//! Pure configuration value objects and hexagonal port trait; no network I/O
//! lives in `tantra-core`.

use std::net::IpAddr;

use thiserror::Error;

use crate::ports::PortError;
use crate::secret::SecretString;

/// Supported proxy URL schemes for [`EgressConfig::proxy_url`].
const ALLOWED_PROXY_SCHEMES: [&str; 3] = ["http://", "https://", "socks5://"];

/// Errors returned by [`EgressConfig::validate`] and [`EgressCheck`].
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum EgressError {
    /// Egress configuration failed validation.
    #[error("invalid egress config: {0}")]
    InvalidConfig(String),
    /// Egress IP check failed.
    #[error("egress check failed: {0}")]
    CheckFailed(String),
    /// Observed egress IP did not match any allowed IP.
    #[error("egress IP {observed} not in allowed set: {allowed:?}")]
    IpMismatch {
        /// Egress IP observed by the check.
        observed: IpAddr,
        /// Allowlisted egress IPs.
        allowed: Vec<IpAddr>,
    },
    /// Egress verification service is unavailable.
    #[error("egress check unavailable: {0}")]
    Unavailable(#[from] PortError),
}

/// Outbound network egress configuration for broker adapters.
///
/// `proxy_url` is stored as [`SecretString`] so proxy credentials are never
/// printed in `Debug` logs and are zeroized on drop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EgressConfig {
    /// Optional local interface IP to bind outbound connections to.
    pub bind_addr: Option<IpAddr>,
    /// Optional outbound proxy URL (redacted in `Debug`).
    pub proxy_url: Option<SecretString>,
    /// Hostnames or CIDR/domain suffixes that bypass `proxy_url`.
    pub no_proxy: Vec<String>,
}

impl EgressConfig {
    /// Validate proxy URL scheme/non-emptiness and `no_proxy` entries.
    pub fn validate(&self) -> Result<(), EgressError> {
        if let Some(proxy) = &self.proxy_url {
            let raw = proxy.expose_secret();
            if raw.trim().is_empty() {
                return Err(EgressError::InvalidConfig(
                    "proxy_url must not be empty".to_owned(),
                ));
            }
            if raw
                .bytes()
                .any(|b| b.is_ascii_control() || b.is_ascii_whitespace())
            {
                return Err(EgressError::InvalidConfig(
                    "proxy_url must not contain whitespace or control characters".to_owned(),
                ));
            }
            let matched_scheme = ALLOWED_PROXY_SCHEMES
                .iter()
                .find(|scheme| raw.starts_with(*scheme));
            match matched_scheme {
                Some(scheme) if raw.len() > scheme.len() => {}
                Some(_) => {
                    return Err(EgressError::InvalidConfig(
                        "proxy_url must include a host after scheme".to_owned(),
                    ));
                }
                None => {
                    return Err(EgressError::InvalidConfig(
                        "proxy_url must use http://, https://, or socks5:// scheme".to_owned(),
                    ));
                }
            }
        }

        for entry in &self.no_proxy {
            if entry.trim().is_empty() {
                return Err(EgressError::InvalidConfig(
                    "no_proxy entries must not be empty".to_owned(),
                ));
            }
        }

        Ok(())
    }
}

/// Hexagonal port for observing the effective outbound egress IP address.
pub trait EgressCheck: Send + Sync {
    /// Observe the current outbound IP address used for broker traffic.
    fn observed_ip(&self) -> Result<IpAddr, EgressError>;
}
