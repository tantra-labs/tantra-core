# 0020 — Private inners on `DatasetId`/`TradeId`/`VenueOrderId` and `Isin::try_new`

- **Severity**: low
- **Source**: Remaining R5 item from retired `tantra-core` plan `0006`

## Gap

1. `DatasetId(pub String)`, `TradeId(pub String)`, and `VenueOrderId(pub String)` in `src/instrument.rs` still expose `pub String` inner fields, allowing empty or unvalidated construction.
2. `InstrumentId.isin` is `Option<String>` with no `Isin::try_new` format/Luhn check.

## Exit Criteria

- Private inner fields with `try_new` / `as_str()` and `#[serde(try_from = "String")]` on `DatasetId`, `TradeId`, and `VenueOrderId`.
- `Isin::try_new` validating 12-char ISO 6166 format and Luhn check digit.
