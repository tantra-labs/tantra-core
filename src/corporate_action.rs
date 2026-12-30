//! Corporate action wire type shared by the ledger and runtime.

use chrono::NaiveDate;
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::ids::AccountId;
use crate::types::{InstrumentId, Money, Quantity};

/// Corporate action type for Indian equities.
///
/// Externally tagged (no `rename_all`) so stored ledger events keep parsing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum CorporateAction {
    /// Stock split: e.g., 1:2 means 1 share becomes 2 shares, price halves
    /// ratio_numerator : ratio_denominator (e.g., 2:1 split = 2/1)
    Split {
        instrument: InstrumentId,
        ratio_numerator: u64,
        ratio_denominator: u64,
        ex_date: NaiveDate,
    },
    /// Bonus issue: e.g., 1:1 bonus means 1 free share for every 1 held
    /// Similar to split but no price change on ex-date (price adjusts by market)
    Bonus {
        instrument: InstrumentId,
        ratio_numerator: u64,
        ratio_denominator: u64,
        ex_date: NaiveDate,
    },
    /// Cash dividend per share (in major currency units, e.g. INR rupees)
    /// Does not affect position quantity, but generates cash income
    Dividend {
        instrument: InstrumentId,
        amount_per_share: Money,
        ex_date: NaiveDate,
        record_date: NaiveDate,
        payment_date: NaiveDate,
    },
    /// Demerger/spin-off: new instrument received proportionally
    /// allocation_ratio: how many new shares per old share (e.g., 1:1 = 1/1)
    Demerger {
        instrument: InstrumentId,
        new_instrument: InstrumentId,
        allocation_numerator: u64,
        allocation_denominator: u64,
        cost_basis_allocation_pct: Decimal, // % of original cost basis allocated to new instrument
        ex_date: NaiveDate,
    },
    /// Free allotment of shares to one account (e.g. an IPO or ESOP grant).
    /// Opens a zero-cost lot; no cash moves and no journal transaction is
    /// posted (the gain is taxed at sale).
    Allotment {
        account: AccountId,
        instrument: InstrumentId,
        quantity: Quantity,
        ex_date: NaiveDate,
    },
}

impl CorporateAction {
    /// Target instrument affected by this corporate action.
    pub fn instrument(&self) -> &InstrumentId {
        match self {
            CorporateAction::Split { instrument, .. }
            | CorporateAction::Bonus { instrument, .. }
            | CorporateAction::Dividend { instrument, .. }
            | CorporateAction::Allotment { instrument, .. }
            | CorporateAction::Demerger { instrument, .. } => instrument,
        }
    }

    /// Get the ex-date of the corporate action.
    pub fn ex_date(&self) -> NaiveDate {
        match self {
            CorporateAction::Split { ex_date, .. }
            | CorporateAction::Bonus { ex_date, .. }
            | CorporateAction::Dividend { ex_date, .. }
            | CorporateAction::Allotment { ex_date, .. }
            | CorporateAction::Demerger { ex_date, .. } => *ex_date,
        }
    }
}
