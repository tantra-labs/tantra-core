# Frozen wire-schema snapshots

- `v{N}_domain_schema.json`: the generated schema (`tantra_core::schema::domain_schema()`) frozen when `SCHEMA_VERSION` was bumped to N.
- `schema/domain/domain_schema.json` is the live generated schema. Regenerate with `make schema`; CI runs `make schema-check`.
- `schema/golden/v{N}/<Type>__<case>.json` holds payload goldens per version. Corpus files inside the support window must deserialize; files for the current version must also round-trip.

## Bump policy

Bump `SCHEMA_VERSION` on any wire-visible change, then run `make schema-freeze` (regenerates, freezes `v{N}`, creates the golden dir). Only additive changes are allowed within the N-2 window (`MIN_SUPPORTED_SCHEMA_VERSION`); `tests/schema_compat_recursive.rs` fails on removed definitions/fields/variants/enum values, newly required fields, narrowed types, changed `$ref`/`format`, and newly forbidden additional properties.

## Legacy snapshots

- `v7` and `v8` are hand-written (older `properties`/`required` shape with `#/components/schemas` refs, no `definitions`). They never matched the derive output (for example, `Tick` has always been a `type`/`data`-tagged enum, but they show it as a flat field bag), so no test checks against them. They are kept as historical record only. The old key-level check in `tests/schema_compatibility_test.rs` was retired with gap 0004.
- `v9` was never frozen and is not recoverable.
- `v10` is the first generated snapshot.

## Documented exemption: `Bar.interval` (v15)

v15 is the first snapshot with the required `Bar.interval` field (tantra-core gap 0009, root plan 0019 P4.3). `tests/schema_compat_recursive.rs` therefore exempts exactly two findings against snapshots older than v15: `definitions/Bar/required: 'interval' is newly required` and the `definitions/MarketEvent/variants/1` (bar variant) change. Every other check stays active; do not extend this allow-list without a new documented decision.
