//! Contract tests for `tantra_core::SecretString` (root gap 0011): redacted
//! `Debug`/`Display`, no `Serialize`, deserialization from a plain string, and
//! explicit `expose_secret()` access only.

use tantra_core::SecretString;

const SECRET: &str = "s3cr3t-totp-seed-JBSWY3DPEHPK3PXP";

static_assertions::assert_not_impl_any!(SecretString: serde::Serialize);
static_assertions::assert_impl_all!(SecretString: zeroize::ZeroizeOnDrop, Send, Sync, Clone);

#[test]
fn debug_and_display_are_redacted() {
    let secret = SecretString::new(SECRET);
    let debug = format!("{secret:?}");
    let display = format!("{secret}");
    assert!(!debug.contains(SECRET), "Debug leaked the secret: {debug}");
    assert!(
        !display.contains(SECRET),
        "Display leaked the secret: {display}"
    );
    assert!(debug.contains("[REDACTED]"));
    assert!(display.contains("[REDACTED]"));
}

#[test]
fn debug_inside_a_containing_struct_is_redacted() {
    #[derive(Debug)]
    #[allow(dead_code)]
    struct Creds {
        api_key: String,
        api_secret: SecretString,
    }
    let creds = Creds {
        api_key: "public-key".into(),
        api_secret: SECRET.into(),
    };
    let debug = format!("{creds:?}");
    assert!(!debug.contains(SECRET));
    assert!(debug.contains("public-key"));
}

#[test]
fn expose_secret_returns_the_value() {
    let secret = SecretString::from(SECRET.to_string());
    assert_eq!(secret.expose_secret(), SECRET);
    assert!(!secret.is_empty());
    assert!(SecretString::default().is_empty());
}

#[test]
fn deserializes_from_a_plain_json_string() {
    let secret: SecretString = serde_json::from_str(&format!("\"{SECRET}\"")).unwrap();
    assert_eq!(secret.expose_secret(), SECRET);
}

#[test]
fn equality_compares_the_inner_value() {
    assert_eq!(SecretString::new("a"), SecretString::new("a"));
    assert_ne!(SecretString::new("a"), SecretString::new("b"));
}
