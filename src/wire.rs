//! Distributed observability and wire transport context.

use chrono::{DateTime, Utc};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::{MIN_SUPPORTED_SCHEMA_VERSION, SCHEMA_VERSION};

/// Zero-dependency W3C trace context carrier.
///
/// Implements the W3C Trace Context Level 1 specification (`traceparent` header).
/// Enables end-to-end distributed tracing across microservices, asynchronous actor
/// hops, audit logs, and external bridges with zero external crate dependencies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
pub struct TraceContext {
    /// 16-byte distributed trace identifier.
    pub trace_id: [u8; 16],
    /// 8-byte parent or current span identifier.
    pub span_id: [u8; 8],
    /// 8-bit trace options flags (bit 0 = recorded/sampled).
    pub trace_flags: u8,
}

impl TraceContext {
    /// Flag indicating that this trace is sampled / recorded.
    pub const SAMPLED: u8 = 0x01;

    /// Create a new trace context with explicit components.
    #[inline]
    pub const fn new(trace_id: [u8; 16], span_id: [u8; 8], trace_flags: u8) -> Self {
        Self {
            trace_id,
            span_id,
            trace_flags,
        }
    }

    /// Create a new sampled root trace context with given identifiers.
    #[inline]
    pub const fn new_root(trace_id: [u8; 16], span_id: [u8; 8]) -> Self {
        Self {
            trace_id,
            span_id,
            trace_flags: Self::SAMPLED,
        }
    }

    /// Derives a child span context carrying the same `trace_id` and `trace_flags`
    /// but with a new `span_id`.
    #[inline]
    pub const fn child_span(&self, new_span_id: [u8; 8]) -> Self {
        Self {
            trace_id: self.trace_id,
            span_id: new_span_id,
            trace_flags: self.trace_flags,
        }
    }

    /// Returns `true` if the recorded/sampled bit is set in `trace_flags`.
    #[inline]
    pub const fn is_sampled(&self) -> bool {
        (self.trace_flags & Self::SAMPLED) == Self::SAMPLED
    }

    /// Formats this trace context as a standard W3C `traceparent` HTTP header string.
    ///
    /// Specification format: `00-{trace_id_hex}-{span_id_hex}-{trace_flags_hex}`
    /// Example: `00-4bf92f3577b34da6a3ce929d0e0e4736-00f067aa0ba902b7-01`
    pub fn to_traceparent(&self) -> String {
        format!(
            "00-{:032x}-{:016x}-{:02x}",
            u128::from_be_bytes(self.trace_id),
            u64::from_be_bytes(self.span_id),
            self.trace_flags
        )
    }

    /// Parses a standard W3C `traceparent` header string into a [`TraceContext`].
    pub fn from_traceparent(header: &str) -> Result<Self, CoreError> {
        let parts: Vec<&str> = header.trim().split('-').collect();
        if parts.len() != 4 {
            return Err(CoreError::Validation(format!(
                "invalid traceparent header: expected 4 hyphen-separated parts, found {}",
                parts.len()
            )));
        }

        let version = parts[0];
        if version != "00" {
            return Err(CoreError::Validation(format!(
                "unsupported traceparent version '{version}' (expected '00')"
            )));
        }

        let trace_id_str = parts[1];
        if trace_id_str.len() != 32 {
            return Err(CoreError::Validation(format!(
                "invalid trace_id length: expected 32 hex chars, found {}",
                trace_id_str.len()
            )));
        }
        let trace_id_val = u128::from_str_radix(trace_id_str, 16).map_err(|e| {
            CoreError::Validation(format!("invalid hex trace_id '{trace_id_str}': {e}"))
        })?;
        if trace_id_val == 0 {
            return Err(CoreError::Validation(
                "invalid trace_id: cannot be all zeros per W3C spec".to_string(),
            ));
        }

        let span_id_str = parts[2];
        if span_id_str.len() != 16 {
            return Err(CoreError::Validation(format!(
                "invalid span_id length: expected 16 hex chars, found {}",
                span_id_str.len()
            )));
        }
        let span_id_val = u64::from_str_radix(span_id_str, 16).map_err(|e| {
            CoreError::Validation(format!("invalid hex span_id '{span_id_str}': {e}"))
        })?;
        if span_id_val == 0 {
            return Err(CoreError::Validation(
                "invalid span_id: cannot be all zeros per W3C spec".to_string(),
            ));
        }

        let flags_str = parts[3];
        if flags_str.len() != 2 {
            return Err(CoreError::Validation(format!(
                "invalid trace_flags length: expected 2 hex chars, found {}",
                flags_str.len()
            )));
        }
        let trace_flags = u8::from_str_radix(flags_str, 16).map_err(|e| {
            CoreError::Validation(format!("invalid hex trace_flags '{flags_str}': {e}"))
        })?;

        Ok(Self {
            trace_id: trace_id_val.to_be_bytes(),
            span_id: span_id_val.to_be_bytes(),
            trace_flags,
        })
    }
}

/// Checks that `found` lies within `MIN_SUPPORTED_SCHEMA_VERSION..=SCHEMA_VERSION`.
pub fn validate_schema_version(found: u32) -> Result<(), CoreError> {
    if (MIN_SUPPORTED_SCHEMA_VERSION..=SCHEMA_VERSION).contains(&found) {
        Ok(())
    } else {
        Err(CoreError::UnsupportedSchemaVersion {
            found,
            min: MIN_SUPPORTED_SCHEMA_VERSION,
            max: SCHEMA_VERSION,
        })
    }
}

/// Versioned wire envelope: a payload stamped with the schema version that
/// produced it. Deserialization fails closed when the stamped version is
/// outside the supported N-2 window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "RawWireEnvelope<T>")]
pub struct WireEnvelope<T> {
    schema_version: u32,
    payload: T,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawWireEnvelope<T> {
    schema_version: u32,
    payload: T,
}

impl<T> TryFrom<RawWireEnvelope<T>> for WireEnvelope<T> {
    type Error = CoreError;

    fn try_from(raw: RawWireEnvelope<T>) -> Result<Self, Self::Error> {
        validate_schema_version(raw.schema_version)?;
        Ok(Self {
            schema_version: raw.schema_version,
            payload: raw.payload,
        })
    }
}

impl<T> WireEnvelope<T> {
    /// Wraps `payload`, stamping the current [`SCHEMA_VERSION`].
    pub fn new(payload: T) -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            payload,
        }
    }

    /// Schema version this envelope was stamped with.
    pub fn schema_version(&self) -> u32 {
        self.schema_version
    }

    /// Borrows the payload.
    pub fn payload(&self) -> &T {
        &self.payload
    }

    /// Consumes the envelope, returning the payload.
    pub fn into_payload(self) -> T {
        self.payload
    }
}

/// Quality of a data point's source.
///
/// There is deliberately no `Synthetic` variant: fabricated fallbacks are
/// forbidden; unavailable data is reported as [`DataQuality::Unavailable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum DataQuality {
    /// Real-time from the primary source.
    Live,
    /// Delayed feed.
    Delayed,
    /// Served from a cache.
    Cached,
    /// Historical replay.
    Replay,
    /// Source could not supply the data.
    Unavailable,
}

/// Where a value came from and how fresh it is. Caller supplies all times.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Provenance {
    /// Source identifier (provider, feed or cache name).
    pub source: String,
    /// Quality of the source.
    pub quality: DataQuality,
    /// Timestamp the value is valid as of.
    pub as_of: DateTime<Utc>,
    /// Age of the value in milliseconds, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub age_ms: Option<u64>,
}

impl Provenance {
    /// Create provenance with no age.
    pub fn new(source: impl Into<String>, quality: DataQuality, as_of: DateTime<Utc>) -> Self {
        Self {
            source: source.into(),
            quality,
            as_of,
            age_ms: None,
        }
    }

    /// Attach the value age in milliseconds.
    pub fn with_age_ms(mut self, age_ms: u64) -> Self {
        self.age_ms = Some(age_ms);
        self
    }
}
