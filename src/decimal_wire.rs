//! Canonical wire representation for bare [`Decimal`] fields (gap 0010).
//!
//! Serialisation emits a JSON **string** of the *normalised* value in plain
//! positional notation (no exponent): `1.50 -> "1.5"`, `1E+2 -> "100"`,
//! `-0 -> "0"`. Deserialisation accepts a string (including scientific
//! notation) or a JSON integer, and rejects floats. The result is normalised.
//!
//! Use with `#[serde(with = "crate::decimal_wire")]`,
//! `#[serde(with = "crate::decimal_wire::option")]` or
//! `#[serde(with = "crate::decimal_wire::vec")]`.

use rust_decimal::Decimal;
use serde::de::{self, Deserializer, Visitor};
use serde::ser::Serializer;
use std::fmt;
use std::str::FromStr;

/// Normalise scale and collapse negative zero.
fn canonical(d: Decimal) -> Decimal {
    let n = d.normalize();
    if n.is_zero() { Decimal::ZERO } else { n }
}

/// Canonical string for a decimal (normalised, positional notation).
#[must_use]
pub fn to_canonical_string(d: Decimal) -> String {
    canonical(d).to_string()
}

/// Parse a decimal from plain or scientific notation and normalise it.
///
/// # Errors
/// Returns a message when the text is not a valid decimal.
pub fn parse_canonical(s: &str) -> Result<Decimal, String> {
    let s = s.trim();
    let parsed = Decimal::from_str(s)
        .or_else(|_| Decimal::from_scientific(s))
        .map_err(|e| format!("invalid decimal `{s}`: {e}"))?;
    Ok(canonical(parsed))
}

struct DecimalVisitor;

impl Visitor<'_> for DecimalVisitor {
    type Value = Decimal;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a decimal string or integer (floats are rejected)")
    }

    fn visit_str<E: de::Error>(self, v: &str) -> Result<Decimal, E> {
        parse_canonical(v).map_err(E::custom)
    }

    fn visit_i64<E: de::Error>(self, v: i64) -> Result<Decimal, E> {
        Ok(canonical(Decimal::from(v)))
    }

    fn visit_u64<E: de::Error>(self, v: u64) -> Result<Decimal, E> {
        Ok(canonical(Decimal::from(v)))
    }

    fn visit_i128<E: de::Error>(self, v: i128) -> Result<Decimal, E> {
        Decimal::try_from_i128_with_scale(v, 0)
            .map(canonical)
            .map_err(E::custom)
    }

    fn visit_u128<E: de::Error>(self, v: u128) -> Result<Decimal, E> {
        i128::try_from(v)
            .map_err(E::custom)
            .and_then(|i| self.visit_i128(i))
    }

    fn visit_f64<E: de::Error>(self, _v: f64) -> Result<Decimal, E> {
        Err(E::custom(
            "floating-point numbers are not accepted for decimals; use a string",
        ))
    }

    fn visit_f32<E: de::Error>(self, _v: f32) -> Result<Decimal, E> {
        Err(E::custom(
            "floating-point numbers are not accepted for decimals; use a string",
        ))
    }
}

/// Serialise a decimal as its canonical string.
///
/// # Errors
/// Propagates serializer errors.
pub fn serialize<S: Serializer>(d: &Decimal, s: S) -> Result<S::Ok, S::Error> {
    s.serialize_str(&to_canonical_string(*d))
}

/// Deserialise a decimal from a string or integer (floats rejected).
///
/// # Errors
/// Fails on floats or unparsable text.
pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Decimal, D::Error> {
    d.deserialize_any(DecimalVisitor)
}

/// `Option<Decimal>` variant.
pub mod option {
    use super::{Decimal, DecimalVisitor};
    use serde::de::{Deserializer, Visitor};
    use serde::ser::Serializer;
    use std::fmt;

    /// # Errors
    /// Propagates serializer errors.
    pub fn serialize<S: Serializer>(d: &Option<Decimal>, s: S) -> Result<S::Ok, S::Error> {
        match d {
            Some(v) => super::serialize(v, s),
            None => s.serialize_none(),
        }
    }

    struct OptVisitor;

    impl<'de> Visitor<'de> for OptVisitor {
        type Value = Option<Decimal>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("null or a decimal string/integer")
        }

        fn visit_none<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: serde::de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            d.deserialize_any(DecimalVisitor).map(Some)
        }
    }

    /// # Errors
    /// Fails on floats or unparsable text.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Decimal>, D::Error> {
        d.deserialize_option(OptVisitor)
    }
}

/// `Vec<Decimal>` variant.
pub mod vec {
    use super::{Decimal, DecimalVisitor};
    use serde::de::{Deserialize, DeserializeSeed, Deserializer};
    use serde::ser::{SerializeSeq, Serializer};

    /// # Errors
    /// Propagates serializer errors.
    pub fn serialize<S: Serializer>(v: &[Decimal], s: S) -> Result<S::Ok, S::Error> {
        let mut seq = s.serialize_seq(Some(v.len()))?;
        for d in v {
            seq.serialize_element(&super::to_canonical_string(*d))?;
        }
        seq.end()
    }

    struct Elem;

    impl<'de> DeserializeSeed<'de> for Elem {
        type Value = Decimal;

        fn deserialize<D: Deserializer<'de>>(self, d: D) -> Result<Decimal, D::Error> {
            d.deserialize_any(DecimalVisitor)
        }
    }

    struct Wrap(Decimal);

    impl<'de> Deserialize<'de> for Wrap {
        fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
            Elem.deserialize(d).map(Wrap)
        }
    }

    /// # Errors
    /// Fails on floats or unparsable text.
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Decimal>, D::Error> {
        let v: Vec<Wrap> = Vec::deserialize(d)?;
        Ok(v.into_iter().map(|w| w.0).collect())
    }
}
