//! Instrument reference/master data — distinct from [`crate::types::InstrumentId`],
//! which is only the lookup key.

use std::fmt;

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::types::{CountryCode, Currency, InstrumentId, Price, Quantity};

/// Canonical alias for [`Instrument`] highlighting that it serves as the full reference-data profile.
pub type InstrumentProfile = Instrument;

/// Broad instrument classification.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum InstrumentKind {
    /// Cash equity.
    Equity,
    /// Exchange-traded fund.
    Etf,
    /// Bond / debt security.
    Bond,
    /// Initial public offering allotment.
    Ipo,
    /// Futures contract.
    Future,
    /// Options contract.
    Option,
    /// Foreign-exchange pair.
    Fx,
    /// Index (not directly tradable; underlying for derivatives).
    Index,
    /// Mutual fund unit.
    MutualFund,
    /// Commodity (spot or non-derivative commodity instrument).
    Commodity,
    /// Anything not covered by the other kinds.
    Other,
}

impl InstrumentKind {
    /// Returns `true` for derivative contracts (futures and options).
    pub fn is_derivative(self) -> bool {
        matches!(self, Self::Future | Self::Option)
    }
}

/// How a broker counts order quantity for an instrument.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum LotUnitMode {
    /// Quantity is expressed in underlying units.
    #[default]
    Units,
    /// Quantity is expressed in contracts (lots), e.g. Zerodha MCX.
    Contracts,
}

#[derive(Deserialize)]
struct BrokerSymbolRefRaw {
    broker: String,
    exchange_segment: String,
    security_id: String,
    #[serde(default)]
    exchange_token: Option<String>,
    #[serde(default)]
    lot_unit_mode: LotUnitMode,
    #[serde(default = "default_quotation_multiplier", with = "crate::decimal_wire")]
    quotation_multiplier: Decimal,
}

fn default_quotation_multiplier() -> Decimal {
    Decimal::ONE
}

/// A broker-specific identity for an instrument.
///
/// The exchange segment and lot unit mode are part of the key because a bare
/// `security_id` is not unique: Dhan reuses securityIds across NFO (`D`) and
/// NCO (`M`) segments, and Zerodha counts MCX quantity in contracts rather
/// than units.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "BrokerSymbolRefRaw")]
pub struct BrokerSymbolRef {
    /// Broker identifier (e.g. `dhan`, `zerodha`).
    broker: String,
    /// Broker exchange segment code.
    exchange_segment: String,
    /// Broker-side security identifier.
    security_id: String,
    /// Optional exchange token.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    exchange_token: Option<String>,
    /// How the broker counts order quantity.
    #[serde(default)]
    lot_unit_mode: LotUnitMode,
    /// Price quotation multiplier (strictly positive, default 1).
    #[serde(default = "default_quotation_multiplier", with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    quotation_multiplier: Decimal,
}

impl TryFrom<BrokerSymbolRefRaw> for BrokerSymbolRef {
    type Error = CoreError;

    fn try_from(raw: BrokerSymbolRefRaw) -> Result<Self, Self::Error> {
        let mut r = Self::try_new(raw.broker, raw.exchange_segment, raw.security_id)?
            .with_lot_unit_mode(raw.lot_unit_mode)
            .with_quotation_multiplier(raw.quotation_multiplier)?;
        r.exchange_token = raw.exchange_token;
        Ok(r)
    }
}

impl BrokerSymbolRef {
    /// Create a validated broker symbol reference.
    ///
    /// # Errors
    /// Returns [`CoreError::InvalidBrokerSymbolRef`] if any string is blank.
    pub fn try_new(
        broker: impl Into<String>,
        exchange_segment: impl Into<String>,
        security_id: impl Into<String>,
    ) -> Result<Self, CoreError> {
        let broker = broker.into().trim().to_string();
        let exchange_segment = exchange_segment.into().trim().to_string();
        let security_id = security_id.into().trim().to_string();
        for (name, v) in [
            ("broker", &broker),
            ("exchange_segment", &exchange_segment),
            ("security_id", &security_id),
        ] {
            if v.is_empty() {
                return Err(CoreError::InvalidBrokerSymbolRef(format!(
                    "{name} must be non-empty"
                )));
            }
        }
        Ok(Self {
            broker,
            exchange_segment,
            security_id,
            exchange_token: None,
            lot_unit_mode: LotUnitMode::default(),
            quotation_multiplier: Decimal::ONE,
        })
    }

    /// Set the exchange token.
    pub fn with_exchange_token(mut self, token: impl Into<String>) -> Self {
        self.exchange_token = Some(token.into());
        self
    }

    /// Set the lot unit mode.
    pub fn with_lot_unit_mode(mut self, mode: LotUnitMode) -> Self {
        self.lot_unit_mode = mode;
        self
    }

    /// Set the quotation multiplier.
    ///
    /// # Errors
    /// Returns [`CoreError::InvalidBrokerSymbolRef`] if `multiplier <= 0`.
    pub fn with_quotation_multiplier(mut self, multiplier: Decimal) -> Result<Self, CoreError> {
        if multiplier <= Decimal::ZERO {
            return Err(CoreError::InvalidBrokerSymbolRef(format!(
                "quotation_multiplier must be positive, got {multiplier}"
            )));
        }
        self.quotation_multiplier = multiplier;
        Ok(self)
    }

    /// Broker identifier.
    pub fn broker(&self) -> &str {
        &self.broker
    }

    /// Broker exchange segment code.
    pub fn exchange_segment(&self) -> &str {
        &self.exchange_segment
    }

    /// Broker security identifier.
    pub fn security_id(&self) -> &str {
        &self.security_id
    }

    /// Optional exchange token.
    pub fn exchange_token(&self) -> Option<&str> {
        self.exchange_token.as_deref()
    }

    /// Lot unit mode.
    pub fn lot_unit_mode(&self) -> LotUnitMode {
        self.lot_unit_mode
    }

    /// Quotation multiplier.
    pub fn quotation_multiplier(&self) -> Decimal {
        self.quotation_multiplier
    }
}

/// Option right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum OptionType {
    /// Call option.
    Call,
    /// Put option.
    Put,
}

/// Direction of a held or closed position.
///
/// Distinct from [`crate::order::OrderSide`], which is the side of a single
/// order or fill, not the resulting net position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "UPPERCASE")]
pub enum PositionSide {
    /// Net long.
    Long,
    /// Net short.
    Short,
}

impl PositionSide {
    /// Returns the opposite position side.
    pub fn opposite(&self) -> Self {
        match self {
            Self::Long => Self::Short,
            Self::Short => Self::Long,
        }
    }
}

#[derive(Deserialize)]
struct InstrumentRaw {
    id: InstrumentId,
    kind: InstrumentKind,
    #[serde(default)]
    currency: Currency,
    #[serde(default)]
    country: CountryCode,
    lot_size: Quantity,
    #[serde(with = "crate::decimal_wire")]
    tick_size: Decimal,
    #[serde(default)]
    expiry: Option<DateTime<Utc>>,
    #[serde(default)]
    strike: Option<Price>,
    #[serde(default)]
    option_type: Option<OptionType>,
    #[serde(default)]
    underlying: Option<InstrumentId>,
    #[serde(default)]
    broker_refs: Vec<BrokerSymbolRef>,
}

/// Full reference-data record / profile for a tradable instrument.
///
/// Enforces `lot_size > 0` and `tick_size > 0` in both [`Instrument::try_new`]
/// and deserialization.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "InstrumentRaw")]
pub struct Instrument {
    /// Canonical lookup key.
    id: InstrumentId,
    /// Broad classification.
    kind: InstrumentKind,
    /// Quoted / base currency for pricing and valuation.
    #[serde(default)]
    currency: Currency,
    /// Country / market jurisdiction code (e.g. IN, US, UK, JP).
    #[serde(default)]
    country: CountryCode,
    /// Exchange-mandated lot size (strictly positive).
    lot_size: Quantity,
    /// Minimum price movement (strictly positive).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    tick_size: Decimal,
    /// Expiry date, for futures and options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expiry: Option<DateTime<Utc>>,
    /// Strike price, for options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    strike: Option<Price>,
    /// Call or put, for options.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    option_type: Option<OptionType>,
    /// Underlying instrument, for derivatives.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    underlying: Option<InstrumentId>,
    /// Broker-specific symbol identities.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    broker_refs: Vec<BrokerSymbolRef>,
}

impl TryFrom<InstrumentRaw> for Instrument {
    type Error = CoreError;

    fn try_from(raw: InstrumentRaw) -> Result<Self, Self::Error> {
        let mut inst = Self::try_new(raw.id, raw.kind, raw.lot_size, raw.tick_size)?
            .with_currency(raw.currency)
            .with_country(raw.country);
        inst.expiry = raw.expiry;
        inst.strike = raw.strike;
        inst.option_type = raw.option_type;
        inst.underlying = raw.underlying;
        inst.broker_refs = raw.broker_refs;
        Ok(inst)
    }
}

impl Instrument {
    /// Create a validated instrument record.
    ///
    /// # Errors
    /// Returns [`CoreError::Validation`] if `lot_size <= 0` or `tick_size <= 0`.
    pub fn try_new(
        id: InstrumentId,
        kind: InstrumentKind,
        lot_size: Quantity,
        tick_size: Decimal,
    ) -> Result<Self, CoreError> {
        if !lot_size.is_positive() {
            return Err(CoreError::Validation(format!(
                "Instrument lot_size must be positive, got {lot_size}"
            )));
        }
        if tick_size <= Decimal::ZERO {
            return Err(CoreError::Validation(format!(
                "Instrument tick_size must be positive, got {tick_size}"
            )));
        }
        Ok(Self {
            id,
            kind,
            currency: Currency::default(),
            country: CountryCode::default(),
            lot_size,
            tick_size,
            expiry: None,
            strike: None,
            option_type: None,
            underlying: None,
            broker_refs: Vec::new(),
        })
    }

    /// Set broker symbol references.
    pub fn with_broker_refs(mut self, refs: Vec<BrokerSymbolRef>) -> Self {
        self.broker_refs = refs;
        self
    }

    /// Broker symbol references.
    pub fn broker_refs(&self) -> &[BrokerSymbolRef] {
        &self.broker_refs
    }

    /// First broker reference for `broker`, if any.
    pub fn broker_ref(&self, broker: &str) -> Option<&BrokerSymbolRef> {
        self.broker_refs.iter().find(|r| r.broker() == broker)
    }

    /// Create a validated cash-equity instrument record.
    pub fn try_equity(
        id: InstrumentId,
        lot_size: Quantity,
        tick_size: Decimal,
    ) -> Result<Self, CoreError> {
        Self::try_new(id, InstrumentKind::Equity, lot_size, tick_size)
    }

    /// Canonical lookup key.
    pub const fn id(&self) -> &InstrumentId {
        &self.id
    }

    /// Broad classification.
    pub const fn kind(&self) -> InstrumentKind {
        self.kind
    }

    /// Quoted / base currency for pricing and valuation.
    pub const fn currency(&self) -> Currency {
        self.currency
    }

    /// Country / market jurisdiction code.
    pub const fn country(&self) -> CountryCode {
        self.country
    }

    /// Exchange-mandated lot size (strictly positive).
    pub const fn lot_size(&self) -> Quantity {
        self.lot_size
    }

    /// Minimum price movement (strictly positive).
    pub const fn tick_size(&self) -> Decimal {
        self.tick_size
    }

    /// Expiry date, for futures and options.
    pub const fn expiry(&self) -> Option<DateTime<Utc>> {
        self.expiry
    }

    /// Strike price, for options.
    pub const fn strike(&self) -> Option<Price> {
        self.strike
    }

    /// Option right (call/put), for options.
    pub const fn option_type(&self) -> Option<OptionType> {
        self.option_type
    }

    /// Underlying instrument, for derivatives.
    pub const fn underlying(&self) -> Option<&InstrumentId> {
        self.underlying.as_ref()
    }

    /// Builder to set quoting currency.
    pub fn with_currency(mut self, currency: Currency) -> Self {
        self.currency = currency;
        self
    }

    /// Builder to set country jurisdiction.
    pub fn with_country(mut self, country: CountryCode) -> Self {
        self.country = country;
        self
    }

    /// Builder to set expiry timestamp.
    pub fn with_expiry(mut self, expiry: DateTime<Utc>) -> Self {
        self.expiry = Some(expiry);
        self
    }

    /// Builder to set option strike price.
    pub fn with_strike(mut self, strike: Price) -> Self {
        self.strike = Some(strike);
        self
    }

    /// Builder to set option right.
    pub fn with_option_type(mut self, option_type: OptionType) -> Self {
        self.option_type = Some(option_type);
        self
    }

    /// Builder to set underlying instrument identifier.
    pub fn with_underlying(mut self, underlying: InstrumentId) -> Self {
        self.underlying = Some(underlying);
        self
    }
}

/// Typed identifier for a historical market-data dataset (distinct from any
/// single instrument or broker).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct DatasetId(pub String);

impl DatasetId {
    /// Wrap a raw dataset identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for DatasetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Typed identifier for a single executed trade/fill, distinct from the
/// platform's own order id.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct TradeId(pub String);

impl TradeId {
    /// Wrap a raw trade identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for TradeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// Exchange/broker-assigned order identifier, distinct from this platform's
/// own `order_id` (see [`crate::order::OrderAck::order_id`]).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(transparent)]
pub struct VenueOrderId(pub String);

impl VenueOrderId {
    /// Wrap a raw venue order identifier.
    pub fn new(id: impl Into<String>) -> Self {
        Self(id.into())
    }
}

impl fmt::Display for VenueOrderId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
