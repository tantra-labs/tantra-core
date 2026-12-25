//! Registry invariants and golden for `docs/config-reference.md`.

use tantra_core::settings::{SETTINGS, lookup, render_reference};

const GOLDEN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/docs/config-reference.md");

#[test]
fn names_unique_and_sorted() {
    for w in SETTINGS.windows(2) {
        assert!(w[0].name < w[1].name, "{} !< {}", w[0].name, w[1].name);
    }
}

#[test]
fn names_are_prefixed_upper_snake() {
    for s in SETTINGS {
        assert!(s.name.starts_with("TANTRA_"), "{}", s.name);
        let bare = s.name.replace("{BROKER}", "X").replace("{FIELD}", "X");
        assert!(
            bare.chars()
                .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
            "{}",
            s.name
        );
        assert!(
            !s.owners.is_empty() && !s.description.is_empty(),
            "{}",
            s.name
        );
    }
}

#[test]
fn secrets_have_no_default() {
    for s in SETTINGS.iter().filter(|s| s.secret) {
        assert!(s.default.is_none(), "{}", s.name);
    }
}

#[test]
fn lookup_exact_pattern_and_unknown() {
    assert_eq!(lookup("TANTRA_DATA_DIR").unwrap().name, "TANTRA_DATA_DIR");
    assert_eq!(
        lookup("TANTRA_ZERODHA_API_KEY").unwrap().name,
        "TANTRA_{BROKER}_{FIELD}"
    );
    assert_eq!(
        lookup("TANTRA_ZERODHA_API_SECRET_FILE").unwrap().name,
        "TANTRA_{BROKER}_{FIELD}"
    );
    assert!(lookup("TANTRA_NOPE").is_none());
    // `{BROKER}` matches only the registered brokers, so a typo is not a credential.
    assert!(lookup("TANTRA_FOO_BAR").is_none());
    assert!(lookup("TANTRA_ZERODA_API_KEY").is_none());
    assert_eq!(
        lookup("TANTRA_DHAN_ACCESS_TOKEN").unwrap().name,
        "TANTRA_{BROKER}_{FIELD}"
    );
    assert!(lookup("OTHER_DATA_DIR").is_none());
}

#[test]
fn reference_matches_golden() {
    let rendered = render_reference();
    if std::env::var("TANTRA_UPDATE_GOLDEN").as_deref() == Ok("1") {
        std::fs::create_dir_all(concat!(env!("CARGO_MANIFEST_DIR"), "/docs")).unwrap();
        std::fs::write(GOLDEN, &rendered).unwrap();
        return;
    }
    let on_disk = std::fs::read_to_string(GOLDEN).expect("docs/config-reference.md missing");
    assert_eq!(on_disk, rendered, "regenerate with TANTRA_UPDATE_GOLDEN=1");
}
