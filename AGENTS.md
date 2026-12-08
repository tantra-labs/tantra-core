# tantra-core

**L0 Kernel (Rust).** Value objects, wire contracts, single source of truth schemas. Every other Rust crate depends on it.

## Invariants
* No I/O or clock; compiles to `wasm32-unknown-unknown`.
* Public wire types derive `JsonSchema` (schemars); OpenAPI 3.1/JSON/MCP schemas are generated, never hand-edited: use `make codegen`.
* Closed `Decision` enum with `#[serde(deny_unknown_fields)]`; value objects self-validate.
* Property tests (`proptest`) for quantization.

## Required skills & rules
* Skills: `simplify` and `code-review` (reviewing subagent, after non-trivial implementation).
* Rules (`.agents/rules/`, read when touching matching files): build-discipline (`--profile prod`, `make prod` before finishing), testing-and-verification (tests only in `tests/`), architecture-and-coupling, interface-first-and-modularity, coding-and-ddd.
* Always `gap-tracking` / `handoff-hygiene` when touching `docs/{gaps,plans}` or `HANDOFF.md`; `subagent-discipline` when delegating.
* Verify: `make -C tantra-core check`, `make -C tantra-core test`, `make -C tantra-core prod`.
