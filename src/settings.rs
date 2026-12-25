//! Central registry of every `TANTRA_*` configuration environment variable.
//!
//! Single source for the generated reference page `docs/config-reference.md`
//! and for the `scripts/check_config_registry.py` guard (root gap 0028).
//! Pure data and pure functions: no I/O, no clock.

use std::fmt::Write as _;

/// Value shape of a setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingKind {
    Text,
    Bool,
    Integer,
    Path,
    Url,
    SocketAddr,
    List,
    Secret,
}

impl SettingKind {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Bool => "bool",
            Self::Integer => "integer",
            Self::Path => "path",
            Self::Url => "url",
            Self::SocketAddr => "socket-addr",
            Self::List => "list",
            Self::Secret => "secret",
        }
    }
}

/// Who the setting is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingScope {
    Operator,
    Test,
}

/// One registered environment setting. A `{BROKER}`/`{FIELD}` placeholder in
/// `name` marks a pattern entry.
#[derive(Debug, Clone, Copy)]
pub struct Setting {
    pub name: &'static str,
    pub kind: SettingKind,
    pub scope: SettingScope,
    pub default: Option<&'static str>,
    pub secret: bool,
    pub owners: &'static [&'static str],
    pub description: &'static str,
}

/// Brokers a `{BROKER}` placeholder matches (the `tantra-exec-auth` credential brokers).
pub const BROKERS: &[&str] = &["ANGELONE", "DHAN", "UPSTOX", "ZERODHA"];

/// All registered settings, sorted by name.
pub const SETTINGS: &[Setting] = &[
    Setting {
        name: "TANTRA_ALLOW_INSECURE_BIND",
        kind: SettingKind::Bool,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-runtime", "tantra-ui"],
        description: "Allow the runtime to bind a non-loopback address without auth.",
    },
    Setting {
        name: "TANTRA_ALLOW_LIVE_PYTHON_ORDERS",
        kind: SettingKind::Bool,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-adapters"],
        description: "Enable live order placement from the Python adapters (equivalent to allow_live=True).",
    },
    Setting {
        name: "TANTRA_API_TOKEN",
        kind: SettingKind::Secret,
        scope: SettingScope::Operator,
        default: None,
        secret: true,
        owners: &["tantra-agent"],
        description: "Bearer token the MCP stdio server uses against the runtime; falls back to TANTRA_RUNTIME_TOKEN.",
    },
    Setting {
        name: "TANTRA_BIN",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("<labs root>/tantra-ui/target/prod/tantra"),
        secret: false,
        owners: &["tantra-ui-web"],
        description: "Backend binary started by scripts/start-backend.sh.",
    },
    Setting {
        name: "TANTRA_BLESS",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-examples"],
        description: "Rewrite example output golden files after an intended layout change.",
    },
    Setting {
        name: "TANTRA_CORS_ORIGIN",
        kind: SettingKind::Url,
        scope: SettingScope::Operator,
        default: Some("http://localhost:3000"),
        secret: false,
        owners: &["tantra-ui-web"],
        description: "CORS origin the dev backend allows.",
    },
    Setting {
        name: "TANTRA_DATABASE_URL",
        kind: SettingKind::Url,
        scope: SettingScope::Operator,
        default: None,
        secret: true,
        owners: &["tantra-runtime"],
        description: "Postgres URL for session persistence; in-memory when unset.",
    },
    Setting {
        name: "TANTRA_DATA_BRIDGE_DB",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("<data dir>/bridge.duckdb"),
        secret: false,
        owners: &["tantra-data"],
        description: "DuckDB bridge database path.",
    },
    Setting {
        name: "TANTRA_DATA_CATALOG_ROOT",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("<lakehouse root>/catalog"),
        secret: false,
        owners: &["tantra-data"],
        description: "Parquet catalog root.",
    },
    Setting {
        name: "TANTRA_DATA_CONFIG",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-data"],
        description: "Optional TOML file (configs/catalog.toml layout).",
    },
    Setting {
        name: "TANTRA_DATA_COVERAGE_LEDGER",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-data"],
        description: "Coverage ledger JSON path.",
    },
    Setting {
        name: "TANTRA_DATA_DIR",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("data"),
        secret: false,
        owners: &[
            "tantra-data",
            "tantra-examples",
            "tantra-ffi",
            "tantra-runtime",
            "tantra-ui-web",
        ],
        description: "Base data directory.",
    },
    Setting {
        name: "TANTRA_DATA_GIT_SHA",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-data"],
        description: "Git SHA recorded in provenance; falls back to GIT_SHA.",
    },
    Setting {
        name: "TANTRA_DATA_LAKEHOUSE_ROOT",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("<data dir>"),
        secret: false,
        owners: &["tantra-data"],
        description: "v3 lakehouse root.",
    },
    Setting {
        name: "TANTRA_DATA_LOG_FORMAT",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: Some("json"),
        secret: false,
        owners: &["tantra-data"],
        description: "Log format: json or text.",
    },
    Setting {
        name: "TANTRA_DATA_LOG_LEVEL",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: Some("INFO"),
        secret: false,
        owners: &["tantra-data"],
        description: "Logging level.",
    },
    Setting {
        name: "TANTRA_DATA_METRICS_TEXTFILE",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-data"],
        description: "Optional Prometheus textfile path.",
    },
    Setting {
        name: "TANTRA_DECISION_AUDIT_DB",
        kind: SettingKind::Url,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "Decision audit store URL for the MCP server.",
    },
    Setting {
        name: "TANTRA_E2E_LAKEHOUSE",
        kind: SettingKind::Path,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-market"],
        description: "Python-written lakehouse root for the reference projection e2e test.",
    },
    Setting {
        name: "TANTRA_ENV",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "Deployment environment marker passed to frontier subprocesses (set to production).",
    },
    Setting {
        name: "TANTRA_HOME",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("~/.tantra"),
        secret: false,
        owners: &["tantra-ui", "tantra-runtime"],
        description: "Root directory for profiles, portfolios, journals and state.",
    },
    Setting {
        name: "TANTRA_JOBS_PATH",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: Some("~/.tantra/jobs.json"),
        secret: false,
        owners: &["tantra-runtime"],
        description: "Async job registry file.",
    },
    Setting {
        name: "TANTRA_LATENCY_TAIL_ENFORCE",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: Some("1"),
        secret: false,
        owners: &["tantra-risk"],
        description: "Set to 0 to stop the latency-tail bench failing on SLA breach.",
    },
    Setting {
        name: "TANTRA_LIBRARY_DATA_ROOT",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-strategies"],
        description: "CSV bar source root for the strategy library.",
    },
    Setting {
        name: "TANTRA_LIBRARY_LAKEHOUSE_ROOT",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-strategies"],
        description: "Lakehouse bar source root for the strategy library (preferred over the CSV root).",
    },
    Setting {
        name: "TANTRA_LIBRARY_MCP_ARGS",
        kind: SettingKind::List,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-runtime"],
        description: "Arguments for the library MCP subprocess.",
    },
    Setting {
        name: "TANTRA_LIBRARY_MCP_CMD",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-runtime"],
        description: "Command that spawns the library MCP subprocess; unset disables /studies/library.",
    },
    Setting {
        name: "TANTRA_LIVE_TESTS",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-adapters"],
        description: "Run live broker integration tests.",
    },
    Setting {
        name: "TANTRA_LLM_BASE_URL",
        kind: SettingKind::Url,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "LLM endpoint for manual integration tests.",
    },
    Setting {
        name: "TANTRA_LLM_MODEL",
        kind: SettingKind::Text,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "LLM model name for manual integration tests.",
    },
    Setting {
        name: "TANTRA_LOG_EVENTS",
        kind: SettingKind::List,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-examples"],
        description: "Comma-separated harness events to log.",
    },
    Setting {
        name: "TANTRA_LOG_LEVEL",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: Some("info"),
        secret: false,
        owners: &["tantra-ui"],
        description: "Log level (deprecated QUANTCEPT_LOG_LEVEL fallback).",
    },
    Setting {
        name: "TANTRA_REGEN_GOLDEN",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-ffi"],
        description: "Regenerate the FFI risk golden file.",
    },
    Setting {
        name: "TANTRA_REGIME_INSTRUMENT",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-runtime"],
        description: "Instrument used for market regime detection in chat tools.",
    },
    Setting {
        name: "TANTRA_REQUIRE_AUTH",
        kind: SettingKind::Bool,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-ui-web"],
        description: "Require runtime authentication in the web UI server.",
    },
    Setting {
        name: "TANTRA_RUNTIME_TOKEN",
        kind: SettingKind::Secret,
        scope: SettingScope::Operator,
        default: None,
        secret: true,
        owners: &["tantra-agent"],
        description: "Bearer token for the runtime URL.",
    },
    Setting {
        name: "TANTRA_RUNTIME_URL",
        kind: SettingKind::Url,
        scope: SettingScope::Operator,
        default: Some("http://localhost:8000"),
        secret: false,
        owners: &["tantra-agent", "tantra-ui-web"],
        description: "Runtime URL the MCP stdio server proxies to.",
    },
    Setting {
        name: "TANTRA_SCHEMA_BLESS",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-core"],
        description: "Regenerate the domain schema snapshot.",
    },
    Setting {
        name: "TANTRA_SEBI_COMPLIANCE",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "Compliance mode passed to frontier subprocesses (set to strict).",
    },
    Setting {
        name: "TANTRA_SERVE_ADDR",
        kind: SettingKind::SocketAddr,
        scope: SettingScope::Operator,
        default: Some("127.0.0.1:8000"),
        secret: false,
        owners: &["tantra-ui-web"],
        description: "Backend listen address.",
    },
    Setting {
        name: "TANTRA_SIM_BACKEND",
        kind: SettingKind::Text,
        scope: SettingScope::Operator,
        default: Some("auto"),
        secret: false,
        owners: &["tantra-ffi"],
        description: "Backtest simulator backend (VYAAPAAR_SIM_BACKEND is a deprecated fallback).",
    },
    Setting {
        name: "TANTRA_STRATEGIES_DIR",
        kind: SettingKind::Path,
        scope: SettingScope::Operator,
        default: None,
        secret: false,
        owners: &["tantra-examples"],
        description: "tantra-strategies checkout; defaults to the sibling checkout.",
    },
    Setting {
        name: "TANTRA_TEST_DATABASE_URL",
        kind: SettingKind::Url,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-runtime"],
        description: "Postgres URL for persistence tests.",
    },
    Setting {
        name: "TANTRA_TEST_UNSET_TOKEN",
        kind: SettingKind::Text,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-ffi"],
        description: "Deliberately unset variable in client tests.",
    },
    Setting {
        name: "TANTRA_TEST_URL",
        kind: SettingKind::Url,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-ffi"],
        description: "Env substitution fixture URL in client tests.",
    },
    Setting {
        name: "TANTRA_UPDATE_GOLDEN",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-core", "tantra-ledger"],
        description: "Rewrite golden files instead of comparing.",
    },
    Setting {
        name: "TANTRA_WRITE_FIXTURES",
        kind: SettingKind::Bool,
        scope: SettingScope::Test,
        default: None,
        secret: false,
        owners: &["tantra-agent"],
        description: "Append live capture to golden fixtures.",
    },
    Setting {
        name: "TANTRA_{BROKER}_{FIELD}",
        kind: SettingKind::Secret,
        scope: SettingScope::Operator,
        default: None,
        secret: true,
        owners: &["tantra-exec", "tantra-adapters"],
        description: "Broker credential (BROKER in ZERODHA, UPSTOX, ANGELONE, DHAN; FIELD such as API_KEY, API_SECRET, ACCESS_TOKEN, PASSWORD, TOTP_SEED, TPIN, USER_ID); a _FILE suffix names a file holding the value.",
    },
];

fn match_pattern(pat: &str, s: &str) -> bool {
    if pat.is_empty() {
        return s.is_empty();
    }
    if let Some(rest) = pat.strip_prefix("{BROKER}") {
        return BROKERS.iter().any(|b| {
            s.strip_prefix(b)
                .is_some_and(|tail| match_pattern(rest, tail))
        });
    }
    let rest = if let Some(r) = pat.strip_prefix("{FIELD}") {
        r
    } else {
        let lit_end = pat.find('{').unwrap_or(pat.len());
        return match s.strip_prefix(&pat[..lit_end]) {
            Some(tail) => match_pattern(&pat[lit_end..], tail),
            None => false,
        };
    };
    let ok = |c: char| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_';
    for (i, c) in s.char_indices() {
        if !ok(c) {
            break;
        }
        let end = i + c.len_utf8();
        if match_pattern(rest, &s[end..]) {
            return true;
        }
    }
    false
}

/// Find the setting for `name`: exact match first, then pattern entries.
/// Pattern (broker credential) entries also accept a `_FILE` suffix.
#[must_use]
pub fn lookup(name: &str) -> Option<&'static Setting> {
    if let Some(s) = SETTINGS.iter().find(|s| s.name == name) {
        return Some(s);
    }
    SETTINGS.iter().find(|s| {
        if !s.name.contains('{') {
            return false;
        }
        match_pattern(s.name, name)
            || (s.secret
                && name
                    .strip_suffix("_FILE")
                    .is_some_and(|b| match_pattern(s.name, b)))
    })
}

fn table(out: &mut String, scope: SettingScope) {
    out.push_str("| Name | Kind | Default | Secret | Owners | Description |\n");
    out.push_str("|---|---|---|---|---|---|\n");
    for s in SETTINGS.iter().filter(|s| s.scope == scope) {
        let default = s
            .default
            .map_or_else(|| "-".to_owned(), |d| format!("`{d}`"));
        let _ = writeln!(
            out,
            "| `{}` | {} | {} | {} | {} | {} |",
            s.name,
            s.kind.as_str(),
            default,
            if s.secret { "yes" } else { "no" },
            s.owners.join(", "),
            s.description.replace('|', "\\|"),
        );
    }
}

/// Render the Markdown configuration reference. Pure.
#[must_use]
pub fn render_reference() -> String {
    let mut out = String::new();
    out.push_str(
        "# Configuration reference\n\n\
This page is generated from `tantra_core::settings`; do not edit it by hand. \
Regenerate with `TANTRA_UPDATE_GOLDEN=1 cargo test --profile prod --test settings_registry_tests` \
from `tantra-core`. `scripts/check_config_registry.py` fails CI when code uses a `TANTRA_*` name that is not listed here.\n\n\
## Naming convention\n\n\
- Every variable has the `TANTRA_` prefix and is upper snake case.\n\
- Broker credentials also accept a `_FILE` variant naming a file that holds the value.\n\
- Where a program also takes flags or a config file, precedence is flag > env > file.\n\
- A `{BROKER}`/`{FIELD}` placeholder in a name marks a pattern entry.\n",
    );
    out.push_str(&format!(
        "- Brokers matching `{{BROKER}}`: {}.\n\n",
        BROKERS
            .iter()
            .map(|b| format!("`{b}`"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    out.push_str("## Operator settings\n\n");
    table(&mut out, SettingScope::Operator);
    out.push_str("\n## Test and tooling settings\n\n");
    table(&mut out, SettingScope::Test);
    out
}
