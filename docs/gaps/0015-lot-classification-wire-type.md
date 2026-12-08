# Gap 0015: No Product-Aware Lot Classification Wire Type

- **Severity**: medium
- **Status**: done in core (SCHEMA_VERSION 19); consumer migration pending
- **Area**: `src/portfolio.rs`
- **Consumers**: `tantra-ledger` (gap `0020`: product-aware lot matching, per-class holding threshold)

## Done (SCHEMA_VERSION 19)

Additive `LotClassification { lot_id, product, holding_threshold_days: Option<u32> }` (`deny_unknown_fields`), `is_long_term(holding_days)` (strictly greater than threshold; `None` never long-term), `delivery_equity(lot_id)` and `DEFAULT_EQUITY_HOLDING_THRESHOLD_DAYS = 365`. `TaxLot`/`MatchedLot` unchanged. Tests: `tests/lot_classification_tests.rs`, golden `tests/golden/lot_classification.json`.

## Remaining

1. `tantra-ledger` gap 0020 consumes the type for lot matching.
