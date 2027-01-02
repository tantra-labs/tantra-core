# Gap Index — `tantra-core`

Per workspace rule `.agents/rules/gap-tracking.md`:
- **Gaps** (`docs/gaps/XXXX-*.md`): individual missing features, stubs, or rule violations.
- **Plans** (`docs/plans/XXXX-*.md`): collections of gaps.
- Numbering is per-repo, sequential, never reused.

## Open Gaps

| # | Title | Severity | Status | Plan |
|---|---|---|---|---|
| [0020](0020-id-newtype-invariants-and-isin.md) | Private inners on `DatasetId`/`TradeId`/`VenueOrderId` and `Isin::try_new` | low | open (2026-12-26) | root [0027](../../../docs/plans/0027-backlog-burn-down.md) §4 |
| [0021](0021-livermore-market-key-and-pyramid-preset.md) | Livermore Market Key DTOs & `livermore_pyramid` `TradeManager` preset | medium | open (2026-12-28) | root [0034](../../../docs/plans/0034-livermore-market-key-and-pivotal-trading.md) (`0027` §4) |
| [0022](0022-declarative-strategy-builder-ir.md) | Declarative Strategy Builder IR (`StrategyBuilderSpec`) | medium | open (2026-12-28) | root [0035](../../../docs/plans/0035-ai-autonomous-strategy-builder-and-recommendation.md) (`0027` §4) |
| [0023](0023-dp-charge-in-fee-breakdown.md) | DP charge missing from `FeeBreakdown` and `IndiaFeeSchedule` | medium | partially closed (2026-12-30; core+market done) | root [0036](../../../docs/plans/0036-portfolio-fees-and-fy-capital-gains.md) |
| [0025](0025-broker-symbol-xref-provenance-and-unified-corporate-actions.md) | `BrokerSymbolRef` token cross-reference, `Provenance` wire metadata, and unified `InstrumentKind`/`CorporateAction` | high | partially closed (2026-12-30; L3/ledger/market adoption left) | [0010](../plans/0010-canonical-kernel-order-instrument-and-port-contracts.md) (root `0037`) |
| [0026](0026-research-extension-dip-deployment-vault-and-import-contracts.md) | Kernel contracts for `FreshnessPolicy`, `CapitalDeploymentPolicy` dip triggers, `ExtensionManifest` / `ArtifactBlock`, `CredentialVault`, and `PortfolioImportPreview` | high | partially closed (2027-01-01; items 1-3 done, v32) | root [0038](../../../docs/plans/0038-research-workbench-dynamic-ui-and-broker-bridge.md) |

## Closed Gaps

Closed and merged gaps are not listed here. Their records (closing commits, follow-ups) live in git history: `git log -p -- docs/gaps/README.md`. Numbers used so far, never reused: 0001, 0002, 0003, 0004, 0005, 0006, 0007, 0008, 0009, 0010, 0011, 0012, 0013, 0014, 0015, 0016, 0017, 0018, 0019, 0024, 0027.
