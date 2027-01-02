//! Artifact blocks returned by research extensions: data grids, chart
//! overlays, metric strips and advisory order-basket proposals
//! (tantra-core gap 0026 item 3).
//!
//! All numeric values are exact decimals on the wire (strings); cells of a
//! data grid stay strings and are parsed against the column type.

use std::collections::HashSet;
use std::str::FromStr;

use chrono::{DateTime, NaiveDate, Utc};
use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::extension::{ExtensionId, ParamKey, check_len, verr};
use crate::{InstrumentId, OrderSide, OrderType, OrderVariety, Price, Product, Quantity};

/// Maximum rows in one data grid.
pub const MAX_GRID_ROWS: usize = 10_000;
/// Maximum legs in one basket proposal.
pub const MAX_BASKET_LEGS: usize = 200;
/// Maximum chars in a non-text data grid cell.
pub const MAX_GRID_CELL_CHARS: usize = 64;

/// Discriminant of an [`ArtifactBlock`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ArtifactBlockKind {
    /// Tabular data.
    DataGrid,
    /// Series and markers over a chart.
    ChartOverlay,
    /// Headline metrics.
    MetricStrip,
    /// Advisory order basket.
    ActionProposal,
}

/// One output block of an extension run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ArtifactBlock {
    /// Tabular data.
    DataGrid(DataGridBlock),
    /// Series and markers over a chart.
    ChartOverlay(ChartOverlayBlock),
    /// Headline metrics.
    MetricStrip(MetricStripBlock),
    /// Advisory order basket.
    ActionProposal(ActionProposalBlock),
}

impl ArtifactBlock {
    /// The block's kind discriminant.
    #[must_use]
    pub fn kind(&self) -> ArtifactBlockKind {
        match self {
            Self::DataGrid(_) => ArtifactBlockKind::DataGrid,
            Self::ChartOverlay(_) => ArtifactBlockKind::ChartOverlay,
            Self::MetricStrip(_) => ArtifactBlockKind::MetricStrip,
            Self::ActionProposal(_) => ArtifactBlockKind::ActionProposal,
        }
    }
}

/// Type of a grid column; cells are parsed against it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum GridColumnType {
    /// Text (<= 1024 chars).
    Text,
    /// Exact decimal.
    Decimal,
    /// `i64`.
    Integer,
    /// `YYYY-MM-DD`.
    Date,
    /// `EXCHANGE:SYMBOL`.
    Instrument,
}

/// Unvalidated parts of a [`GridColumn`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GridColumnParts {
    /// Column key.
    pub key: ParamKey,
    /// Header label (1..=128).
    pub label: String,
    /// Cell type, serialized as `type`.
    #[serde(rename = "type")]
    pub column_type: GridColumnType,
}

/// One validated grid column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "GridColumnParts", deny_unknown_fields)]
pub struct GridColumn {
    /// Column key.
    key: ParamKey,
    /// Header label (1..=128).
    label: String,
    /// Cell type, serialized as `type`.
    #[serde(rename = "type")]
    column_type: GridColumnType,
}

impl TryFrom<GridColumnParts> for GridColumn {
    type Error = CoreError;

    fn try_from(p: GridColumnParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl GridColumn {
    /// Validate and build a column.
    ///
    /// # Errors
    /// `CoreError::Validation` when the label is not 1..=128 chars.
    pub fn try_new(p: GridColumnParts) -> Result<Self, CoreError> {
        check_len("column label", &p.label, 1, 128)?;
        Ok(Self {
            key: p.key,
            label: p.label,
            column_type: p.column_type,
        })
    }

    /// Column key.
    #[must_use]
    pub fn key(&self) -> &ParamKey {
        &self.key
    }

    /// Header label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Cell type.
    #[must_use]
    pub fn column_type(&self) -> GridColumnType {
        self.column_type
    }
}

fn check_cell(t: GridColumnType, cell: &str) -> Result<(), CoreError> {
    if t != GridColumnType::Text && cell.chars().count() > MAX_GRID_CELL_CHARS {
        return verr(format!(
            "non-text grid cell exceeds {MAX_GRID_CELL_CHARS} chars"
        ));
    }
    let ok = match t {
        GridColumnType::Text => cell.chars().count() <= 1024,
        GridColumnType::Decimal => Decimal::from_str(cell).is_ok(),
        GridColumnType::Integer => cell.parse::<i64>().is_ok(),
        GridColumnType::Date => NaiveDate::parse_from_str(cell, "%Y-%m-%d").is_ok(),
        GridColumnType::Instrument => InstrumentId::parse_qualified(cell).is_ok(),
    };
    if !ok {
        return verr(format!("grid cell does not parse as {t:?}"));
    }
    Ok(())
}

/// Unvalidated parts of a [`DataGridBlock`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DataGridBlockParts {
    /// Optional title (<= 128).
    #[serde(default)]
    pub title: Option<String>,
    /// Columns (1..=64, unique keys).
    pub columns: Vec<GridColumn>,
    /// Rows of string cells.
    pub rows: Vec<Vec<String>>,
}

/// Validated data grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "DataGridBlockParts", deny_unknown_fields)]
pub struct DataGridBlock {
    /// Optional title (<= 128).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    /// Columns (1..=64, unique keys).
    columns: Vec<GridColumn>,
    /// Rows of string cells; each parses per its column type.
    rows: Vec<Vec<String>>,
}

impl TryFrom<DataGridBlockParts> for DataGridBlock {
    type Error = CoreError;

    fn try_from(p: DataGridBlockParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl DataGridBlock {
    /// Validate and build a grid.
    ///
    /// # Errors
    /// `CoreError::Validation` on shape or cell-parse violations.
    pub fn try_new(p: DataGridBlockParts) -> Result<Self, CoreError> {
        if let Some(t) = &p.title {
            check_len("grid title", t, 0, 128)?;
        }
        if p.columns.is_empty() || p.columns.len() > 64 {
            return verr("grid columns must number 1..=64");
        }
        let mut keys = HashSet::new();
        for c in &p.columns {
            if !keys.insert(c.key.as_str()) {
                return verr("duplicate grid column key");
            }
        }
        if p.rows.len() > MAX_GRID_ROWS {
            return verr(format!("at most {MAX_GRID_ROWS} grid rows allowed"));
        }
        for row in &p.rows {
            if row.len() != p.columns.len() {
                return verr("grid row length must equal column count");
            }
            for (cell, col) in row.iter().zip(&p.columns) {
                check_cell(col.column_type(), cell)?;
            }
        }
        Ok(Self {
            title: p.title,
            columns: p.columns,
            rows: p.rows,
        })
    }

    /// Optional title.
    #[must_use]
    pub fn title(&self) -> Option<&str> {
        self.title.as_deref()
    }

    /// Columns.
    #[must_use]
    pub fn columns(&self) -> &[GridColumn] {
        &self.columns
    }

    /// Rows of string cells.
    #[must_use]
    pub fn rows(&self) -> &[Vec<String>] {
        &self.rows
    }
}

/// One time/value point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SeriesPoint {
    /// Timestamp.
    pub ts: DateTime<Utc>,
    /// Exact value.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    pub value: Decimal,
}

/// Unvalidated parts of an [`OverlaySeries`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OverlaySeriesParts {
    /// Series name (1..=64).
    pub name: String,
    /// Points, strictly increasing by `ts` (<= 100_000).
    pub points: Vec<SeriesPoint>,
}

/// Validated named series.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "OverlaySeriesParts", deny_unknown_fields)]
pub struct OverlaySeries {
    /// Series name (1..=64).
    name: String,
    /// Points, strictly increasing by `ts` (<= 100_000).
    points: Vec<SeriesPoint>,
}

impl TryFrom<OverlaySeriesParts> for OverlaySeries {
    type Error = CoreError;

    fn try_from(p: OverlaySeriesParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl OverlaySeries {
    /// Validate and build a series.
    ///
    /// # Errors
    /// `CoreError::Validation` on bad name, size or ordering.
    pub fn try_new(p: OverlaySeriesParts) -> Result<Self, CoreError> {
        check_len("series name", &p.name, 1, 64)?;
        if p.points.len() > 100_000 {
            return verr("at most 100000 series points allowed");
        }
        if p.points.windows(2).any(|w| w[0].ts >= w[1].ts) {
            return verr("series timestamps must be strictly increasing");
        }
        Ok(Self {
            name: p.name,
            points: p.points,
        })
    }

    /// Series name.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Points, strictly increasing by `ts`.
    #[must_use]
    pub fn points(&self) -> &[SeriesPoint] {
        &self.points
    }
}

/// Marker glyph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MarkerShape {
    /// Up arrow.
    ArrowUp,
    /// Down arrow.
    ArrowDown,
    /// Circle.
    Circle,
    /// Square.
    Square,
}

/// Unvalidated parts of a [`ChartMarker`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartMarkerParts {
    /// Timestamp.
    pub ts: DateTime<Utc>,
    /// Price level.
    pub price: Price,
    /// Glyph.
    pub shape: MarkerShape,
    /// Label (<= 64).
    #[serde(default)]
    pub label: Option<String>,
}

/// Validated chart marker.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ChartMarkerParts", deny_unknown_fields)]
pub struct ChartMarker {
    /// Timestamp.
    ts: DateTime<Utc>,
    /// Price level.
    price: Price,
    /// Glyph.
    shape: MarkerShape,
    /// Label (<= 64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    label: Option<String>,
}

impl TryFrom<ChartMarkerParts> for ChartMarker {
    type Error = CoreError;

    fn try_from(p: ChartMarkerParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ChartMarker {
    /// Validate and build a marker.
    ///
    /// # Errors
    /// `CoreError::Validation` when the label exceeds 64 chars.
    pub fn try_new(p: ChartMarkerParts) -> Result<Self, CoreError> {
        if let Some(l) = &p.label {
            check_len("marker label", l, 0, 64)?;
        }
        Ok(Self {
            ts: p.ts,
            price: p.price,
            shape: p.shape,
            label: p.label,
        })
    }

    /// Timestamp.
    #[must_use]
    pub fn ts(&self) -> DateTime<Utc> {
        self.ts
    }

    /// Price level.
    #[must_use]
    pub fn price(&self) -> &Price {
        &self.price
    }

    /// Glyph.
    #[must_use]
    pub fn shape(&self) -> MarkerShape {
        self.shape
    }

    /// Label, if any.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }
}

/// Unvalidated parts of a [`ChartOverlayBlock`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChartOverlayBlockParts {
    /// Charted instrument.
    pub instrument: InstrumentId,
    /// Series (<= 16, unique names).
    #[serde(default)]
    pub series: Vec<OverlaySeries>,
    /// Markers (<= 10_000).
    #[serde(default)]
    pub markers: Vec<ChartMarker>,
}

/// Validated chart overlay.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ChartOverlayBlockParts", deny_unknown_fields)]
pub struct ChartOverlayBlock {
    /// Charted instrument.
    instrument: InstrumentId,
    /// Series (<= 16, unique names).
    #[serde(default)]
    series: Vec<OverlaySeries>,
    /// Markers (<= 10_000).
    #[serde(default)]
    markers: Vec<ChartMarker>,
}

impl TryFrom<ChartOverlayBlockParts> for ChartOverlayBlock {
    type Error = CoreError;

    fn try_from(p: ChartOverlayBlockParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ChartOverlayBlock {
    /// Validate and build an overlay.
    ///
    /// # Errors
    /// `CoreError::Validation` on empty content, oversize or duplicate names.
    pub fn try_new(p: ChartOverlayBlockParts) -> Result<Self, CoreError> {
        if p.series.is_empty() && p.markers.is_empty() {
            return verr("overlay needs at least one series or marker");
        }
        if p.series.len() > 16 {
            return verr("at most 16 overlay series allowed");
        }
        if p.markers.len() > 10_000 {
            return verr("at most 10000 markers allowed");
        }
        let mut names = HashSet::new();
        for s in &p.series {
            if !names.insert(s.name.as_str()) {
                return verr("duplicate overlay series name");
            }
        }
        Ok(Self {
            instrument: p.instrument,
            series: p.series,
            markers: p.markers,
        })
    }

    /// Charted instrument.
    #[must_use]
    pub fn instrument(&self) -> &InstrumentId {
        &self.instrument
    }

    /// Series.
    #[must_use]
    pub fn series(&self) -> &[OverlaySeries] {
        &self.series
    }

    /// Markers.
    #[must_use]
    pub fn markers(&self) -> &[ChartMarker] {
        &self.markers
    }
}

/// Display format of a metric.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum MetricFormat {
    /// Plain decimal.
    Decimal,
    /// Percent points.
    Percent,
    /// Currency amount.
    Currency,
    /// Integer.
    Integer,
}

/// Unvalidated parts of a [`Metric`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricParts {
    /// Label (1..=64).
    pub label: String,
    /// Exact value.
    #[serde(with = "crate::decimal_wire")]
    pub value: Decimal,
    /// Display format.
    pub format: MetricFormat,
}

/// One validated headline metric.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "MetricParts", deny_unknown_fields)]
pub struct Metric {
    /// Label (1..=64).
    label: String,
    /// Exact value.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    value: Decimal,
    /// Display format.
    format: MetricFormat,
}

impl TryFrom<MetricParts> for Metric {
    type Error = CoreError;

    fn try_from(p: MetricParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl Metric {
    /// Validate and build a metric.
    ///
    /// # Errors
    /// `CoreError::Validation` when the label is not 1..=64 chars.
    pub fn try_new(p: MetricParts) -> Result<Self, CoreError> {
        check_len("metric label", &p.label, 1, 64)?;
        Ok(Self {
            label: p.label,
            value: p.value,
            format: p.format,
        })
    }

    /// Label.
    #[must_use]
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Exact value.
    #[must_use]
    pub fn value(&self) -> Decimal {
        self.value
    }

    /// Display format.
    #[must_use]
    pub fn format(&self) -> MetricFormat {
        self.format
    }
}

/// Unvalidated parts of a [`MetricStripBlock`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MetricStripBlockParts {
    /// Metrics (1..=32).
    pub metrics: Vec<Metric>,
}

/// Validated metric strip.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "MetricStripBlockParts", deny_unknown_fields)]
pub struct MetricStripBlock {
    /// Metrics (1..=32).
    metrics: Vec<Metric>,
}

impl TryFrom<MetricStripBlockParts> for MetricStripBlock {
    type Error = CoreError;

    fn try_from(p: MetricStripBlockParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl MetricStripBlock {
    /// Validate and build a strip.
    ///
    /// # Errors
    /// `CoreError::Validation` on bad count or label length.
    pub fn try_new(p: MetricStripBlockParts) -> Result<Self, CoreError> {
        if p.metrics.is_empty() || p.metrics.len() > 32 {
            return verr("metrics must number 1..=32");
        }
        Ok(Self { metrics: p.metrics })
    }

    /// Metrics.
    #[must_use]
    pub fn metrics(&self) -> &[Metric] {
        &self.metrics
    }
}

/// Strategic-index rebalance churn classification for a basket leg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum IndexChurnAction {
    /// Held outside the reconstituted strategic index; exited at market (`target_qty = 0`).
    ExitedDrop,
    /// Newly added to the strategic index.
    NewAddition,
    /// Existing constituent trimmed to target weight.
    Trimmed,
    /// Existing constituent topped up via SIP / recycled proceeds.
    ToppedUp,
    /// Existing constituent already at target quantity.
    Unchanged,
}

/// Execution wave ordering for a multi-leg basket.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum BasketExecutionSequence {
    /// Execute cash-freeing sells first (Wave 1), then buys (Wave 2) once proceeds settle/free.
    SellFirstCashFreeing,
    /// Execute margin-reducing / protective buys first (Wave 1), then short legs (Wave 2).
    BuyFirstMarginBenefit,
    /// All legs are independent and may be dispatched in parallel within broker rate limits.
    ParallelBounded,
}

/// Unvalidated parts of [`BasketExecutionReadiness`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasketExecutionReadinessParts {
    /// Total net cash required for buy legs + fees (non-negative).
    #[serde(with = "crate::decimal_wire")]
    pub net_cash_required: Decimal,
    /// Available broker cash balance (e.g. Dhan `/v2/fundlimit`, non-negative).
    #[serde(with = "crate::decimal_wire")]
    pub available_broker_cash: Decimal,
    /// Exact cash deposit delta needed (`max(0, net_cash_required - available_broker_cash)` or surplus).
    #[serde(with = "crate::decimal_wire")]
    pub funding_delta: Decimal,
    /// Broker margin required from `/v2/margincalculator/multi` (non-negative).
    #[serde(with = "crate::decimal_wire")]
    pub broker_margin_required: Decimal,
    /// Estimated hedge margin benefit (non-negative).
    #[serde(with = "crate::decimal_wire")]
    pub hedge_margin_benefit: Decimal,
    /// Whether CDSL eDIS authorisation is required for any sell leg.
    pub edis_required: bool,
    /// Whether `SharedRiskEngine` pre-check passed for all legs.
    pub risk_precheck_passed: bool,
    /// Atomic approval ticket id minted by `POST /api/v2/baskets/propose` (1..=128).
    #[serde(default)]
    pub approval_ticket_id: Option<String>,
    /// Expiration timestamp for the approval ticket.
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
}

/// Broker funding, margin, eDIS, and risk-gate readiness for an [`ActionProposalBlock`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "BasketExecutionReadinessParts", deny_unknown_fields)]
pub struct BasketExecutionReadiness {
    /// Total net cash required for buy legs + fees (non-negative).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    net_cash_required: Decimal,
    /// Available broker cash balance (non-negative).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    available_broker_cash: Decimal,
    /// Exact cash deposit delta needed.
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    funding_delta: Decimal,
    /// Broker margin required (non-negative).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    broker_margin_required: Decimal,
    /// Estimated hedge margin benefit (non-negative).
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    hedge_margin_benefit: Decimal,
    /// Whether CDSL eDIS authorisation is required.
    edis_required: bool,
    /// Whether `SharedRiskEngine` pre-check passed.
    risk_precheck_passed: bool,
    /// Atomic approval ticket id (1..=128).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    approval_ticket_id: Option<String>,
    /// Expiration timestamp for the approval ticket.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    expires_at: Option<DateTime<Utc>>,
}

impl TryFrom<BasketExecutionReadinessParts> for BasketExecutionReadiness {
    type Error = CoreError;

    fn try_from(p: BasketExecutionReadinessParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl BasketExecutionReadiness {
    /// Validate and build readiness metadata.
    ///
    /// # Errors
    /// `CoreError::Validation` on negative amounts or invalid `approval_ticket_id` length.
    pub fn try_new(p: BasketExecutionReadinessParts) -> Result<Self, CoreError> {
        if p.net_cash_required.is_sign_negative() {
            return verr("net_cash_required must be >= 0");
        }
        if p.available_broker_cash.is_sign_negative() {
            return verr("available_broker_cash must be >= 0");
        }
        if p.broker_margin_required.is_sign_negative() {
            return verr("broker_margin_required must be >= 0");
        }
        if p.hedge_margin_benefit.is_sign_negative() {
            return verr("hedge_margin_benefit must be >= 0");
        }
        if let Some(id) = &p.approval_ticket_id {
            check_len("approval_ticket_id", id, 1, 128)?;
        }
        Ok(Self {
            net_cash_required: p.net_cash_required,
            available_broker_cash: p.available_broker_cash,
            funding_delta: p.funding_delta,
            broker_margin_required: p.broker_margin_required,
            hedge_margin_benefit: p.hedge_margin_benefit,
            edis_required: p.edis_required,
            risk_precheck_passed: p.risk_precheck_passed,
            approval_ticket_id: p.approval_ticket_id,
            expires_at: p.expires_at,
        })
    }

    /// Total net cash required.
    #[must_use]
    pub fn net_cash_required(&self) -> Decimal {
        self.net_cash_required
    }

    /// Available broker cash.
    #[must_use]
    pub fn available_broker_cash(&self) -> Decimal {
        self.available_broker_cash
    }

    /// Funding delta (shortfall if positive, surplus if negative).
    #[must_use]
    pub fn funding_delta(&self) -> Decimal {
        self.funding_delta
    }

    /// Broker margin required.
    #[must_use]
    pub fn broker_margin_required(&self) -> Decimal {
        self.broker_margin_required
    }

    /// Estimated hedge margin benefit.
    #[must_use]
    pub fn hedge_margin_benefit(&self) -> Decimal {
        self.hedge_margin_benefit
    }

    /// Whether CDSL eDIS is required.
    #[must_use]
    pub fn edis_required(&self) -> bool {
        self.edis_required
    }

    /// Whether `SharedRiskEngine` pre-check passed.
    #[must_use]
    pub fn risk_precheck_passed(&self) -> bool {
        self.risk_precheck_passed
    }

    /// Atomic approval ticket id, if staged.
    #[must_use]
    pub fn approval_ticket_id(&self) -> Option<&str> {
        self.approval_ticket_id.as_deref()
    }

    /// Ticket expiry timestamp, if any.
    #[must_use]
    pub fn expires_at(&self) -> Option<DateTime<Utc>> {
        self.expires_at
    }
}

/// Unvalidated parts of a [`BasketLeg`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BasketLegParts {
    /// Instrument.
    pub instrument: InstrumentId,
    /// Side.
    pub side: OrderSide,
    /// Quantity (`> 0`).
    pub quantity: Quantity,
    /// Order type.
    pub order_type: OrderType,
    /// Limit price, when applicable.
    #[serde(default)]
    pub limit_price: Option<Price>,
    /// Product (Delivery/Intraday/Normal/Mtf).
    #[serde(default)]
    pub product: Option<Product>,
    /// Order variety (Regular/Amo/Cover/SuperBracket/...).
    #[serde(default)]
    pub variety: Option<OrderVariety>,
    /// Estimated statutory + brokerage fee (`>= 0`).
    #[serde(default, with = "crate::decimal_wire::option")]
    pub estimated_fee: Option<Decimal>,
    /// Strategic-index churn classification.
    #[serde(default)]
    pub churn_action: Option<IndexChurnAction>,
    /// Rationale (<= 512).
    #[serde(default)]
    pub rationale: Option<String>,
}

/// One validated basket leg.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "BasketLegParts", deny_unknown_fields)]
pub struct BasketLeg {
    /// Instrument.
    instrument: InstrumentId,
    /// Side.
    side: OrderSide,
    /// Quantity (`> 0`).
    quantity: Quantity,
    /// Order type.
    order_type: OrderType,
    /// Limit price, when applicable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit_price: Option<Price>,
    /// Product.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    product: Option<Product>,
    /// Order variety.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    variety: Option<OrderVariety>,
    /// Estimated fee (`>= 0`).
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::decimal_wire::option"
    )]
    #[schemars(with = "Option<String>")]
    estimated_fee: Option<Decimal>,
    /// Strategic-index churn classification.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    churn_action: Option<IndexChurnAction>,
    /// Rationale (<= 512).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    rationale: Option<String>,
}

impl TryFrom<BasketLegParts> for BasketLeg {
    type Error = CoreError;

    fn try_from(p: BasketLegParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl BasketLeg {
    /// Validate and build a leg.
    ///
    /// # Errors
    /// `CoreError::Validation` on zero quantity, negative fee, or long rationale.
    pub fn try_new(p: BasketLegParts) -> Result<Self, CoreError> {
        if !p.quantity.is_positive() {
            return verr("basket leg quantity must be > 0");
        }
        if let Some(fee) = p.estimated_fee
            && fee.is_sign_negative()
        {
            return verr("basket leg estimated_fee must be >= 0");
        }
        if let Some(r) = &p.rationale {
            check_len("rationale", r, 0, 512)?;
        }
        Ok(Self {
            instrument: p.instrument,
            side: p.side,
            quantity: p.quantity,
            order_type: p.order_type,
            limit_price: p.limit_price,
            product: p.product,
            variety: p.variety,
            estimated_fee: p.estimated_fee,
            churn_action: p.churn_action,
            rationale: p.rationale,
        })
    }

    /// Instrument.
    #[must_use]
    pub fn instrument(&self) -> &InstrumentId {
        &self.instrument
    }

    /// Side.
    #[must_use]
    pub fn side(&self) -> OrderSide {
        self.side
    }

    /// Quantity.
    #[must_use]
    pub fn quantity(&self) -> &Quantity {
        &self.quantity
    }

    /// Order type.
    #[must_use]
    pub fn order_type(&self) -> &OrderType {
        &self.order_type
    }

    /// Limit price, if any.
    #[must_use]
    pub fn limit_price(&self) -> Option<&Price> {
        self.limit_price.as_ref()
    }

    /// Product, if any.
    #[must_use]
    pub fn product(&self) -> Option<Product> {
        self.product
    }

    /// Order variety, if any.
    #[must_use]
    pub fn variety(&self) -> Option<OrderVariety> {
        self.variety
    }

    /// Estimated fee, if any.
    #[must_use]
    pub fn estimated_fee(&self) -> Option<Decimal> {
        self.estimated_fee
    }

    /// Strategic-index churn classification, if any.
    #[must_use]
    pub fn churn_action(&self) -> Option<IndexChurnAction> {
        self.churn_action
    }

    /// Rationale, if any.
    #[must_use]
    pub fn rationale(&self) -> Option<&str> {
        self.rationale.as_deref()
    }
}

/// Unvalidated parts of an [`OrderBasketProposal`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OrderBasketProposalParts {
    /// Proposing extension.
    pub extension_id: ExtensionId,
    /// Title (1..=128).
    pub title: String,
    /// Legs (1..=200, at most one leg per canonical `(exchange, symbol)`).
    pub legs: Vec<BasketLeg>,
}

/// Advisory basket of orders proposed by an extension.
///
/// A proposal is untrusted advisory data: it never reaches a broker except as
/// staged `Decision`s through the shared `RiskEngine` (AGENTS.md: AI/script
/// output is untrusted).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "OrderBasketProposalParts", deny_unknown_fields)]
pub struct OrderBasketProposal {
    /// Proposing extension.
    extension_id: ExtensionId,
    /// Title (1..=128).
    title: String,
    /// Legs (1..=200, at most one leg per canonical `(exchange, symbol)`).
    legs: Vec<BasketLeg>,
}

impl TryFrom<OrderBasketProposalParts> for OrderBasketProposal {
    type Error = CoreError;

    fn try_from(p: OrderBasketProposalParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl OrderBasketProposal {
    /// Validate and build a proposal.
    ///
    /// # Errors
    /// `CoreError::Validation` on bad title, leg count or duplicate canonical instrument.
    pub fn try_new(p: OrderBasketProposalParts) -> Result<Self, CoreError> {
        check_len("basket title", &p.title, 1, 128)?;
        if p.legs.is_empty() || p.legs.len() > MAX_BASKET_LEGS {
            return verr(format!("basket legs must number 1..={MAX_BASKET_LEGS}"));
        }
        let mut seen = HashSet::new();
        for l in &p.legs {
            let c = l.instrument.canonical_listing();
            if !seen.insert((c.exchange(), c.symbol().to_owned())) {
                return verr("duplicate canonical instrument in basket");
            }
        }
        Ok(Self {
            extension_id: p.extension_id,
            title: p.title,
            legs: p.legs,
        })
    }

    /// Proposing extension.
    #[must_use]
    pub fn extension_id(&self) -> &ExtensionId {
        &self.extension_id
    }

    /// Title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Legs.
    #[must_use]
    pub fn legs(&self) -> &[BasketLeg] {
        &self.legs
    }
}

/// Block carrying an advisory basket proposal.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ActionProposalBlock {
    /// The advisory basket.
    basket: OrderBasketProposal,
    /// Recommended execution wave sequence.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sequence: Option<BasketExecutionSequence>,
    /// Broker funding, margin, eDIS, and risk readiness.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    readiness: Option<BasketExecutionReadiness>,
}

impl ActionProposalBlock {
    /// Wrap a validated basket.
    #[must_use]
    pub fn new(basket: OrderBasketProposal) -> Self {
        Self {
            basket,
            sequence: None,
            readiness: None,
        }
    }

    /// Wrap a validated basket with execution sequence and readiness metadata.
    #[must_use]
    pub fn with_readiness(
        basket: OrderBasketProposal,
        sequence: Option<BasketExecutionSequence>,
        readiness: Option<BasketExecutionReadiness>,
    ) -> Self {
        Self {
            basket,
            sequence,
            readiness,
        }
    }

    /// The advisory basket.
    #[must_use]
    pub fn basket(&self) -> &OrderBasketProposal {
        &self.basket
    }

    /// Recommended execution wave sequence, if any.
    #[must_use]
    pub fn sequence(&self) -> Option<BasketExecutionSequence> {
        self.sequence
    }

    /// Broker funding, margin, eDIS, and risk readiness, if any.
    #[must_use]
    pub fn readiness(&self) -> Option<&BasketExecutionReadiness> {
        self.readiness.as_ref()
    }
}
