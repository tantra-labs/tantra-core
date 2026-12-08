//! Pure Indian statutory rate tables (per-segment exchange turnover fees and
//! MCX/CDS/SEBI statutory rates). Zero I/O, zero clock, `Decimal` only.
//! Relocated from `tantra-ledger` (plan 0026 Phase 0.3, gap 0016) so L1
//! siblings need not depend on the ledger.

pub mod segments;
pub mod statutory;
