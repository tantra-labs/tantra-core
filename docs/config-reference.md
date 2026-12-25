# Configuration reference

This page is generated from `tantra_core::settings`; do not edit it by hand. Regenerate with `TANTRA_UPDATE_GOLDEN=1 cargo test --profile prod --test settings_registry_tests` from `tantra-core`. `scripts/check_config_registry.py` fails CI when code uses a `TANTRA_*` name that is not listed here.

## Naming convention

- Every variable has the `TANTRA_` prefix and is upper snake case.
- Broker credentials also accept a `_FILE` variant naming a file that holds the value.
- Where a program also takes flags or a config file, precedence is flag > env > file.
- A `{BROKER}`/`{FIELD}` placeholder in a name marks a pattern entry.
- Brokers matching `{BROKER}`: `ANGELONE`, `DHAN`, `UPSTOX`, `ZERODHA`.

## Operator settings

| Name | Kind | Default | Secret | Owners | Description |
|---|---|---|---|---|---|
| `TANTRA_ALLOW_INSECURE_BIND` | bool | - | no | tantra-runtime, tantra-ui | Allow the runtime to bind a non-loopback address without auth. |
| `TANTRA_ALLOW_LIVE_PYTHON_ORDERS` | bool | - | no | tantra-adapters | Enable live order placement from the Python adapters (equivalent to allow_live=True). |
| `TANTRA_API_TOKEN` | secret | - | yes | tantra-agent | Bearer token the MCP stdio server uses against the runtime; falls back to TANTRA_RUNTIME_TOKEN. |
| `TANTRA_BIN` | path | `<labs root>/tantra-ui/target/prod/tantra` | no | tantra-ui-web | Backend binary started by scripts/start-backend.sh. |
| `TANTRA_CORS_ORIGIN` | url | `http://localhost:3000` | no | tantra-ui-web | CORS origin the dev backend allows. |
| `TANTRA_DATABASE_URL` | url | - | yes | tantra-runtime | Postgres URL for session persistence; in-memory when unset. |
| `TANTRA_DATA_BRIDGE_DB` | path | `<data dir>/bridge.duckdb` | no | tantra-data | DuckDB bridge database path. |
| `TANTRA_DATA_CATALOG_ROOT` | path | `<lakehouse root>/catalog` | no | tantra-data | Parquet catalog root. |
| `TANTRA_DATA_CONFIG` | path | - | no | tantra-data | Optional TOML file (configs/catalog.toml layout). |
| `TANTRA_DATA_COVERAGE_LEDGER` | path | - | no | tantra-data | Coverage ledger JSON path. |
| `TANTRA_DATA_DIR` | path | `data` | no | tantra-data, tantra-examples, tantra-ffi, tantra-runtime, tantra-ui-web | Base data directory. |
| `TANTRA_DATA_GIT_SHA` | text | - | no | tantra-data | Git SHA recorded in provenance; falls back to GIT_SHA. |
| `TANTRA_DATA_LAKEHOUSE_ROOT` | path | `<data dir>` | no | tantra-data | v3 lakehouse root. |
| `TANTRA_DATA_LOG_FORMAT` | text | `json` | no | tantra-data | Log format: json or text. |
| `TANTRA_DATA_LOG_LEVEL` | text | `INFO` | no | tantra-data | Logging level. |
| `TANTRA_DATA_METRICS_TEXTFILE` | path | - | no | tantra-data | Optional Prometheus textfile path. |
| `TANTRA_DECISION_AUDIT_DB` | url | - | no | tantra-agent | Decision audit store URL for the MCP server. |
| `TANTRA_ENV` | text | - | no | tantra-agent | Deployment environment marker passed to frontier subprocesses (set to production). |
| `TANTRA_HOME` | path | `~/.tantra` | no | tantra-ui, tantra-runtime | Root directory for profiles, portfolios, journals and state. |
| `TANTRA_JOBS_PATH` | path | `~/.tantra/jobs.json` | no | tantra-runtime | Async job registry file. |
| `TANTRA_LIBRARY_DATA_ROOT` | path | - | no | tantra-strategies | CSV bar source root for the strategy library. |
| `TANTRA_LIBRARY_LAKEHOUSE_ROOT` | path | - | no | tantra-strategies | Lakehouse bar source root for the strategy library (preferred over the CSV root). |
| `TANTRA_LIBRARY_MCP_ARGS` | list | - | no | tantra-runtime | Arguments for the library MCP subprocess. |
| `TANTRA_LIBRARY_MCP_CMD` | text | - | no | tantra-runtime | Command that spawns the library MCP subprocess; unset disables /studies/library. |
| `TANTRA_LOG_EVENTS` | list | - | no | tantra-examples | Comma-separated harness events to log. |
| `TANTRA_LOG_LEVEL` | text | `info` | no | tantra-ui | Log level (deprecated QUANTCEPT_LOG_LEVEL fallback). |
| `TANTRA_REGIME_INSTRUMENT` | text | - | no | tantra-runtime | Instrument used for market regime detection in chat tools. |
| `TANTRA_REQUIRE_AUTH` | bool | - | no | tantra-ui-web | Require runtime authentication in the web UI server. |
| `TANTRA_RUNTIME_TOKEN` | secret | - | yes | tantra-agent | Bearer token for the runtime URL. |
| `TANTRA_RUNTIME_URL` | url | `http://localhost:8000` | no | tantra-agent, tantra-ui-web | Runtime URL the MCP stdio server proxies to. |
| `TANTRA_SEBI_COMPLIANCE` | text | - | no | tantra-agent | Compliance mode passed to frontier subprocesses (set to strict). |
| `TANTRA_SERVE_ADDR` | socket-addr | `127.0.0.1:8000` | no | tantra-ui-web | Backend listen address. |
| `TANTRA_SIM_BACKEND` | text | `auto` | no | tantra-ffi | Backtest simulator backend (VYAAPAAR_SIM_BACKEND is a deprecated fallback). |
| `TANTRA_STRATEGIES_DIR` | path | - | no | tantra-examples | tantra-strategies checkout; defaults to the sibling checkout. |
| `TANTRA_{BROKER}_{FIELD}` | secret | - | yes | tantra-exec, tantra-adapters | Broker credential (BROKER in ZERODHA, UPSTOX, ANGELONE, DHAN; FIELD such as API_KEY, API_SECRET, ACCESS_TOKEN, PASSWORD, TOTP_SEED, TPIN, USER_ID); a _FILE suffix names a file holding the value. |

## Test and tooling settings

| Name | Kind | Default | Secret | Owners | Description |
|---|---|---|---|---|---|
| `TANTRA_BLESS` | bool | - | no | tantra-examples | Rewrite example output golden files after an intended layout change. |
| `TANTRA_E2E_LAKEHOUSE` | path | - | no | tantra-market | Python-written lakehouse root for the reference projection e2e test. |
| `TANTRA_LATENCY_TAIL_ENFORCE` | bool | `1` | no | tantra-risk | Set to 0 to stop the latency-tail bench failing on SLA breach. |
| `TANTRA_LIVE_TESTS` | bool | - | no | tantra-adapters | Run live broker integration tests. |
| `TANTRA_LLM_BASE_URL` | url | - | no | tantra-agent | LLM endpoint for manual integration tests. |
| `TANTRA_LLM_MODEL` | text | - | no | tantra-agent | LLM model name for manual integration tests. |
| `TANTRA_REGEN_GOLDEN` | bool | - | no | tantra-ffi | Regenerate the FFI risk golden file. |
| `TANTRA_SCHEMA_BLESS` | bool | - | no | tantra-core | Regenerate the domain schema snapshot. |
| `TANTRA_TEST_DATABASE_URL` | url | - | no | tantra-runtime | Postgres URL for persistence tests. |
| `TANTRA_TEST_UNSET_TOKEN` | text | - | no | tantra-ffi | Deliberately unset variable in client tests. |
| `TANTRA_TEST_URL` | url | - | no | tantra-ffi | Env substitution fixture URL in client tests. |
| `TANTRA_UPDATE_GOLDEN` | bool | - | no | tantra-core, tantra-ledger | Rewrite golden files instead of comparing. |
| `TANTRA_WRITE_FIXTURES` | bool | - | no | tantra-agent | Append live capture to golden fixtures. |
