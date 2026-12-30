# Plans Index — `tantra-core`

Per workspace rule `.agents/rules/gap-tracking.md`:
- **Gaps** (`docs/gaps/XXXX-*.md`): individual missing features, stubs, or rule violations.
- **Plans** (`docs/plans/XXXX-*.md`): collections of gaps.
- When implemented, plan documents are cleaned up from `docs/plans/` and recorded in this index.
- Numbering is per-repo, sequential, never reused.

The former `docs/roadmap/` directory has been dismantled into this index: the
completed Tier 0 milestones (value objects, wire contracts, golden vectors,
quant primitives, analytics gates) live in `docs/design/` (architecture + module
references + implementation record); the only remaining roadmap item
(call-site consolidation) is gap 0001, tracked by plan 0002.

## Active Plans

| # | Title | Target Scope | Status |
|---|---|---|---|
| [0010](0010-canonical-kernel-order-instrument-and-port-contracts.md) | Canonical Kernel Order, Symbology, Provenance, and Port Contracts (`OrderVariety`, `ModifyRequest`, `BrokerSymbolRef`, `Provenance`, unified `InstrumentKind`/`CorporateAction`) | `tantra-core` (`order`, `product`, `instrument`, `ports`, `wire`) | Phase 1 done (gap 0024, `17f4aca`, `57c9aef`); Phase 2 core done, adoption left (gap 0025) (2026-12-30; root plan `0037`) |

## Implemented Plans

Implemented, retired and superseded plans are not listed here. Their records (closing commits, follow-ups) live in git history: `git log -p -- docs/plans/README.md`. Numbers used so far, never reused: 0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008, 0009.
