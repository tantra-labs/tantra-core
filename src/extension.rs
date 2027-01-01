//! User research-extension manifests: identity, parameter forms and declared
//! outputs (tantra-core gap 0026 item 3).
//!
//! The manifest is pure data. Executing an extension happens at L3; the
//! manifest `kind` (for example `Allocator` for
//! [`crate::WeightingModelSpec::Extension`]) is checked there.

use std::collections::HashSet;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::InstrumentId;
use crate::artifact::ArtifactBlockKind;
use crate::error::CoreError;

/// Maximum parameters in one manifest.
pub const MAX_EXTENSION_PARAMS: usize = 64;

pub(crate) fn verr<T>(msg: impl Into<String>) -> Result<T, CoreError> {
    Err(CoreError::Validation(msg.into()))
}

pub(crate) fn check_len(name: &str, s: &str, min: usize, max: usize) -> Result<(), CoreError> {
    let n = s.chars().count();
    if n < min || n > max {
        return verr(format!("{name} length must be in {min}..={max}"));
    }
    Ok(())
}

/// Stable extension identifier: 1..=64 chars of `[a-z0-9_.-]`, starting with `[a-z]`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct ExtensionId(String);

impl ExtensionId {
    /// Validate and build an id.
    ///
    /// # Errors
    /// `CoreError::Validation` on length or charset violations.
    pub fn try_new(s: impl Into<String>) -> Result<Self, CoreError> {
        let s = s.into();
        check_len("extension id", &s, 1, 64)?;
        let mut chars = s.chars();
        if !chars.next().is_some_and(|c| c.is_ascii_lowercase()) {
            return verr("extension id must start with [a-z]");
        }
        if !s
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, '_' | '.' | '-'))
        {
            return verr("extension id must match [a-z0-9_.-]");
        }
        Ok(Self(s))
    }

    /// The id as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ExtensionId {
    type Error = CoreError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::try_new(s)
    }
}

impl From<ExtensionId> for String {
    fn from(v: ExtensionId) -> Self {
        v.0
    }
}

/// Snake-case identifier `[a-z][a-z0-9_]{0,63}` (parameter and column keys).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "String", into = "String")]
#[schemars(with = "String")]
pub struct ParamKey(String);

impl ParamKey {
    /// Validate and build a key.
    ///
    /// # Errors
    /// `CoreError::Validation` when not `[a-z][a-z0-9_]{0,63}`.
    pub fn try_new(s: impl Into<String>) -> Result<Self, CoreError> {
        let s = s.into();
        check_len("key", &s, 1, 64)?;
        if !s.chars().next().is_some_and(|c| c.is_ascii_lowercase()) {
            return verr("key must start with [a-z]");
        }
        if !s
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        {
            return verr("key must match [a-z0-9_]");
        }
        Ok(Self(s))
    }

    /// The key as a string slice.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for ParamKey {
    type Error = CoreError;

    fn try_from(s: String) -> Result<Self, Self::Error> {
        Self::try_new(s)
    }
}

impl From<ParamKey> for String {
    fn from(v: ParamKey) -> Self {
        v.0
    }
}

/// What an extension does; checked against its consumer at L3.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionKind {
    /// Filters a universe.
    Screener,
    /// Computes studies for charts and grids.
    Study,
    /// Produces target weights (see [`crate::WeightingModelSpec::Extension`]).
    Allocator,
    /// Decides deployment timing or size.
    DeploymentPolicy,
    /// Full strategy.
    Strategy,
}

/// Typed parameter with optional bounds and default.
///
/// Note: validated through [`ParamFieldSpec`] (whose constructor calls
/// [`ParamType::validate`], which stays public); it does not validate itself
/// on deserialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ParamType {
    /// Signed integer.
    Integer {
        /// Inclusive lower bound.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        min: Option<i64>,
        /// Inclusive upper bound.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        max: Option<i64>,
        /// Default value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<i64>,
    },
    /// Exact decimal (string wire).
    Decimal {
        /// Inclusive lower bound.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            with = "crate::decimal_wire::option"
        )]
        #[schemars(with = "Option<String>")]
        min: Option<Decimal>,
        /// Inclusive upper bound.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            with = "crate::decimal_wire::option"
        )]
        #[schemars(with = "Option<String>")]
        max: Option<Decimal>,
        /// Default value.
        #[serde(
            default,
            skip_serializing_if = "Option::is_none",
            with = "crate::decimal_wire::option"
        )]
        #[schemars(with = "Option<String>")]
        default: Option<Decimal>,
    },
    /// Boolean flag.
    Boolean {
        /// Default value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<bool>,
    },
    /// One of a fixed option list.
    Choice {
        /// Options (1..=64, unique, non-empty).
        options: Vec<String>,
        /// Default; must be one of `options`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    /// Free text.
    Text {
        /// Maximum length in chars (1..=4096).
        max_len: u32,
        /// Default value.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    /// A single instrument.
    Instrument {
        /// Default instrument.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<InstrumentId>,
    },
    /// A named universe.
    Universe {
        /// Default universe name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        default: Option<String>,
    },
    /// A calendar date.
    Date {
        /// Default date.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[schemars(with = "Option<String>")]
        default: Option<NaiveDate>,
    },
}

fn bounds_ok<T: PartialOrd + Copy>(
    name: &str,
    min: Option<T>,
    max: Option<T>,
    default: Option<T>,
) -> Result<(), CoreError> {
    if let (Some(lo), Some(hi)) = (min, max)
        && lo > hi
    {
        return verr(format!("{name}: min must be <= max"));
    }
    if let Some(d) = default {
        if min.is_some_and(|lo| d < lo) || max.is_some_and(|hi| d > hi) {
            return verr(format!("{name}: default outside bounds"));
        }
    }
    Ok(())
}

impl ParamType {
    /// Check bounds, defaults and option lists.
    ///
    /// # Errors
    /// `CoreError::Validation` on any violation.
    pub fn validate(&self) -> Result<(), CoreError> {
        match self {
            Self::Integer { min, max, default } => bounds_ok("integer", *min, *max, *default),
            Self::Decimal { min, max, default } => bounds_ok("decimal", *min, *max, *default),
            Self::Choice { options, default } => {
                if options.is_empty() || options.len() > 64 {
                    return verr("choice options must number 1..=64");
                }
                let mut seen = HashSet::new();
                for o in options {
                    check_len("choice option", o, 1, 128)?;
                    if !seen.insert(o.as_str()) {
                        return verr("duplicate choice option");
                    }
                }
                if default.as_ref().is_some_and(|d| !options.contains(d)) {
                    return verr("choice default must be one of the options");
                }
                Ok(())
            }
            Self::Text { max_len, default } => {
                if *max_len == 0 || *max_len > 4096 {
                    return verr("text max_len must be in 1..=4096");
                }
                if default
                    .as_ref()
                    .is_some_and(|d| d.chars().count() > *max_len as usize)
                {
                    return verr("text default exceeds max_len");
                }
                Ok(())
            }
            Self::Universe { default } => {
                if let Some(d) = default {
                    check_len("universe default", d, 1, 128)?;
                }
                Ok(())
            }
            Self::Boolean { .. } | Self::Instrument { .. } | Self::Date { .. } => Ok(()),
        }
    }
}

/// Unvalidated parts of a [`ParamFieldSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParamFieldSpecParts {
    /// Parameter key.
    pub key: ParamKey,
    /// Display label (1..=128).
    pub label: String,
    /// Help text (<= 1024).
    #[serde(default)]
    pub description: Option<String>,
    /// Whether a value must be supplied.
    #[serde(default)]
    pub required: bool,
    /// Typed shape, serialized as `type`.
    #[serde(rename = "type")]
    pub param_type: ParamType,
}

/// One validated parameter form field.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ParamFieldSpecParts", deny_unknown_fields)]
pub struct ParamFieldSpec {
    /// Parameter key.
    key: ParamKey,
    /// Display label (1..=128).
    label: String,
    /// Help text (<= 1024).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    /// Whether a value must be supplied.
    #[serde(default)]
    required: bool,
    /// Typed shape, serialized as `type`.
    #[serde(rename = "type")]
    param_type: ParamType,
}

impl TryFrom<ParamFieldSpecParts> for ParamFieldSpec {
    type Error = CoreError;

    fn try_from(p: ParamFieldSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ParamFieldSpec {
    /// Validate and build a field.
    ///
    /// # Errors
    /// `CoreError::Validation` on bad label, description or type.
    pub fn try_new(p: ParamFieldSpecParts) -> Result<Self, CoreError> {
        check_len("param label", &p.label, 1, 128)?;
        if let Some(d) = &p.description {
            check_len("param description", d, 0, 1024)?;
        }
        p.param_type.validate()?;
        Ok(Self {
            key: p.key,
            label: p.label,
            description: p.description,
            required: p.required,
            param_type: p.param_type,
        })
    }

    /// Parameter key.
    #[must_use]
    pub fn key(&self) -> &ParamKey {
        &self.key
    }

    /// Display label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Help text, if any.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Whether a value must be supplied.
    #[must_use]
    pub fn required(&self) -> bool {
        self.required
    }

    /// Typed shape.
    #[must_use]
    pub fn param_type(&self) -> &ParamType {
        &self.param_type
    }
}

/// Unvalidated parts of an [`ExtensionManifest`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionManifestParts {
    /// Extension id.
    pub id: ExtensionId,
    /// Semver `MAJOR.MINOR.PATCH`.
    pub version: String,
    /// Kind.
    pub kind: ExtensionKind,
    /// Title (1..=128).
    pub title: String,
    /// Description.
    #[serde(default)]
    pub description: Option<String>,
    /// Parameters (<= 64, unique keys).
    #[serde(default)]
    pub params: Vec<ParamFieldSpec>,
    /// Declared output block kinds (1..=8, unique).
    pub outputs: Vec<ArtifactBlockKind>,
}

/// Validated extension manifest.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ExtensionManifestParts", deny_unknown_fields)]
pub struct ExtensionManifest {
    /// Extension id.
    id: ExtensionId,
    /// Semver `MAJOR.MINOR.PATCH`.
    version: String,
    /// Kind.
    kind: ExtensionKind,
    /// Title (1..=128).
    title: String,
    /// Description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    /// Parameters (<= 64, unique keys).
    #[serde(default)]
    params: Vec<ParamFieldSpec>,
    /// Declared output block kinds (1..=8, unique).
    outputs: Vec<ArtifactBlockKind>,
}

impl TryFrom<ExtensionManifestParts> for ExtensionManifest {
    type Error = CoreError;

    fn try_from(p: ExtensionManifestParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

fn semver_ok(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3
        && parts
            .iter()
            .all(|p| !p.is_empty() && p.len() <= 9 && p.chars().all(|c| c.is_ascii_digit()))
}

impl ExtensionManifest {
    /// Validate and build a manifest.
    ///
    /// # Errors
    /// `CoreError::Validation` on any invariant violation.
    pub fn try_new(p: ExtensionManifestParts) -> Result<Self, CoreError> {
        if !semver_ok(&p.version) {
            return verr("version must be MAJOR.MINOR.PATCH digits");
        }
        check_len("title", &p.title, 1, 128)?;
        if let Some(d) = &p.description {
            check_len("description", d, 0, 2048)?;
        }
        if p.params.len() > MAX_EXTENSION_PARAMS {
            return verr(format!("at most {MAX_EXTENSION_PARAMS} params allowed"));
        }
        let mut keys = HashSet::new();
        for f in &p.params {
            if !keys.insert(f.key.as_str()) {
                return verr("duplicate param key");
            }
        }
        if p.outputs.is_empty() || p.outputs.len() > 8 {
            return verr("outputs must number 1..=8");
        }
        let mut kinds = HashSet::new();
        for k in &p.outputs {
            if !kinds.insert(*k) {
                return verr("duplicate output kind");
            }
        }
        Ok(Self {
            id: p.id,
            version: p.version,
            kind: p.kind,
            title: p.title,
            description: p.description,
            params: p.params,
            outputs: p.outputs,
        })
    }

    /// Extension id.
    #[must_use]
    pub fn id(&self) -> &ExtensionId {
        &self.id
    }

    /// Semver `MAJOR.MINOR.PATCH`.
    #[must_use]
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Kind.
    #[must_use]
    pub fn kind(&self) -> ExtensionKind {
        self.kind
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Description, if any.
    #[must_use]
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    /// Parameter form fields.
    #[must_use]
    pub fn params(&self) -> &[ParamFieldSpec] {
        &self.params
    }

    /// Declared output block kinds.
    #[must_use]
    pub fn outputs(&self) -> &[ArtifactBlockKind] {
        &self.outputs
    }
}
