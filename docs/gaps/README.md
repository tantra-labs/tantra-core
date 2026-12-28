# Gap Index — `tantra-core`

Per workspace rule `.agents/rules/gap-tracking.md`:
- **Gaps** (`docs/gaps/XXXX-*.md`): individual missing features, stubs, or rule violations.
- **Plans** (`docs/plans/XXXX-*.md`): collections of gaps.
- Numbering is per-repo, sequential, never reused.

## Open Gaps

| # | Title | Severity | Status | Plan |
|---|---|---|---|---|
| [0020](0020-id-newtype-invariants-and-isin.md) | Private inners on `DatasetId`/`TradeId`/`VenueOrderId` and `Isin::try_new` | low | open (2026-12-26) | root [0027](../../../docs/plans/0027-backlog-burn-down.md) §4 |

## Closed Gaps

Closed and merged gaps are not listed here. Their records (closing commits, follow-ups) live in git history: `git log -p -- docs/gaps/README.md`. Numbers used so far, never reused: 0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008, 0009, 0010, 0011, 0012, 0013, 0014, 0015, 0016, 0017, 0018, 0019.
