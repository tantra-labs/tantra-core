//! AI-first dynamic 3-column workspace projection contracts (tantra-core gap 0027).
//!
//! `WorkspaceProjection` lets L3 (`tantra-agent` / `tantra-runtime` ACP and MCP
//! sessions) project server-minted `ArtifactId`s and parameterized native panel
//! queries into the Web UI's Middle (`center`) and Right (`right`) Dockview
//! columns without ever embedding raw numeric cells in LLM prose.

use rust_decimal::Decimal;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::CoreError;
use crate::extension::{check_len, verr};
use crate::{IndexId, InstrumentId, MarketCapBucket, Provenance, Sector};

/// Maximum nesting depth for a compound [`UniverseExpr`].
pub const MAX_UNIVERSE_EXPR_DEPTH: usize = 8;
/// Maximum center panes in a single [`WorkspaceProjection`].
pub const MAX_CENTER_PANES: usize = 16;
/// Maximum right-dock tabs in a single [`RightInspectorSpec`].
pub const MAX_RIGHT_TABS: usize = 12;
/// Maximum filter rules in a [`ScreenerQuerySpec`].
pub const MAX_SCREENER_FILTERS: usize = 32;

/// Layout mode for the Middle (`center`) Dockview column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum CenterLayoutMode {
    /// Single full-width pane.
    Single,
    /// Two or more panes arranged side-by-side.
    SplitVertical,
    /// Two or more panes stacked vertically.
    SplitHorizontal,
    /// Tabbed panes inside the center grid (default).
    #[default]
    Tabs,
}

/// Visual mode for the Right Dockview column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum RightColumnMode {
    /// Right column stays collapsed (default on pure center research turns).
    #[default]
    Collapsed,
    /// Right column opens focused on a staged basket approval ticket.
    FocusedBasket,
    /// Right column opens with one or more inspector / screen-result tabs.
    ExpandedInspector,
}

/// Focus policy governing how a turn updates the Right Dockview column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema, Default)]
#[serde(rename_all = "snake_case")]
pub enum RightFocusPolicy {
    /// Do not open the right column if the user has it collapsed.
    #[default]
    PreserveCollapsed,
    /// Add or update the right-dock tab in the background without stealing focus.
    BackgroundTab,
    /// Open the right column (if collapsed) and activate the projected tab.
    ActivateTab,
}

/// Compound universe algebra supporting `OR`/`AND` across indices, sectors, and market caps.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(
    tag = "kind",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum UniverseExpr {
    /// Members of a named index (e.g., `niftymidcap150`).
    Index(IndexId),
    /// Instruments in a given sector (e.g., `Financial Services`).
    Sector(Sector),
    /// Instruments in a given market-cap bucket (e.g., `MidCap`).
    MarketCap(MarketCapBucket),
    /// Explicit single instrument.
    Symbol(InstrumentId),
    /// Intersection of child expressions (`1..` children).
    And(Vec<UniverseExpr>),
    /// Union of child expressions (`1..` children).
    Or(Vec<UniverseExpr>),
}

impl UniverseExpr {
    /// Validate recursion depth and non-empty composite nodes.
    ///
    /// # Errors
    /// `CoreError::Validation` if depth exceeds [`MAX_UNIVERSE_EXPR_DEPTH`] or
    /// any `And`/`Or` node is empty.
    pub fn validate(&self) -> Result<(), CoreError> {
        self.validate_depth(1)
    }

    fn validate_depth(&self, depth: usize) -> Result<(), CoreError> {
        if depth > MAX_UNIVERSE_EXPR_DEPTH {
            return verr(format!(
                "universe expression depth exceeds {MAX_UNIVERSE_EXPR_DEPTH}"
            ));
        }
        match self {
            Self::Index(_) | Self::Sector(_) | Self::MarketCap(_) | Self::Symbol(_) => Ok(()),
            Self::And(children) | Self::Or(children) => {
                if children.is_empty() {
                    return verr("universe expression And/Or must have at least one child");
                }
                for child in children {
                    child.validate_depth(depth + 1)?;
                }
                Ok(())
            }
        }
    }
}

/// Comparison operator for a [`ScreenerFilterRule`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum ScreenerFilterOp {
    /// Strictly greater than `value`.
    Gt,
    /// Greater than or equal to `value`.
    Gte,
    /// Strictly less than `value`.
    Lt,
    /// Less than or equal to `value`.
    Lte,
    /// Equal to `value`.
    Eq,
    /// Inclusive range `[value, max]`.
    Between,
}

/// One exact `Decimal` filter predicate in a [`ScreenerQuerySpec`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ScreenerFilterRuleParts", deny_unknown_fields)]
pub struct ScreenerFilterRule {
    field: String,
    op: ScreenerFilterOp,
    #[serde(with = "crate::decimal_wire")]
    #[schemars(with = "String")]
    value: Decimal,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        with = "crate::decimal_wire::option"
    )]
    #[schemars(with = "Option<String>")]
    max: Option<Decimal>,
}

/// Unvalidated parts of a [`ScreenerFilterRule`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenerFilterRuleParts {
    /// Metric field key (e.g., `return_1w`, `pct_from_52w_low`, `rvol_20`).
    pub field: String,
    /// Comparison operator.
    pub op: ScreenerFilterOp,
    /// Primary comparison value.
    #[serde(with = "crate::decimal_wire")]
    pub value: Decimal,
    /// Upper bound when `op == Between`.
    #[serde(default, with = "crate::decimal_wire::option")]
    pub max: Option<Decimal>,
}

impl TryFrom<ScreenerFilterRuleParts> for ScreenerFilterRule {
    type Error = CoreError;

    fn try_from(p: ScreenerFilterRuleParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ScreenerFilterRule {
    /// Validate and build a filter rule.
    ///
    /// # Errors
    /// `CoreError::Validation` on empty/oversize field or invalid `Between` bounds.
    pub fn try_new(p: ScreenerFilterRuleParts) -> Result<Self, CoreError> {
        check_len("screener filter field", &p.field, 1, 64)?;
        if p.op == ScreenerFilterOp::Between {
            let max = p
                .max
                .ok_or_else(|| CoreError::Validation("between filter requires max".into()))?;
            if max < p.value {
                return verr("between filter max must be >= value");
            }
        }
        Ok(Self {
            field: p.field,
            op: p.op,
            value: p.value,
            max: p.max,
        })
    }

    /// Metric field key.
    #[must_use]
    pub fn field(&self) -> &str {
        &self.field
    }

    /// Comparison operator.
    #[must_use]
    pub fn op(&self) -> ScreenerFilterOp {
        self.op
    }

    /// Primary comparison value.
    #[must_use]
    pub fn value(&self) -> Decimal {
        self.value
    }

    /// Upper bound for `Between`, if any.
    #[must_use]
    pub fn max(&self) -> Option<Decimal> {
        self.max
    }
}

/// Unvalidated parts of a [`ScreenerQuerySpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScreenerQuerySpecParts {
    /// Optional compound universe expression.
    #[serde(default)]
    pub universe: Option<UniverseExpr>,
    /// Exact decimal metric predicates (`0..=32`).
    #[serde(default)]
    pub filters: Vec<ScreenerFilterRule>,
    /// Optional sort field key (`1..=64`).
    #[serde(default)]
    pub sort_by: Option<String>,
    /// Sort descending when `true`.
    #[serde(default)]
    pub sort_desc: bool,
    /// Optional row cap (`1..=1000`).
    #[serde(default)]
    pub limit: Option<u32>,
}

/// Canonical screener query specification compiled from natural language or presets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "ScreenerQuerySpecParts", deny_unknown_fields)]
pub struct ScreenerQuerySpec {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    universe: Option<UniverseExpr>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    filters: Vec<ScreenerFilterRule>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sort_by: Option<String>,
    #[serde(default)]
    sort_desc: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    limit: Option<u32>,
}

impl TryFrom<ScreenerQuerySpecParts> for ScreenerQuerySpec {
    type Error = CoreError;

    fn try_from(p: ScreenerQuerySpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl ScreenerQuerySpec {
    /// Validate and build a screener query spec.
    ///
    /// # Errors
    /// `CoreError::Validation` on invalid universe expression, too many filters, or invalid limit.
    pub fn try_new(p: ScreenerQuerySpecParts) -> Result<Self, CoreError> {
        if let Some(u) = &p.universe {
            u.validate()?;
        }
        if p.filters.len() > MAX_SCREENER_FILTERS {
            return verr(format!(
                "screener filters cannot exceed {MAX_SCREENER_FILTERS}"
            ));
        }
        if let Some(s) = &p.sort_by {
            check_len("sort_by", s, 1, 64)?;
        }
        if let Some(limit) = p.limit
            && (limit == 0 || limit > 1_000)
        {
            return verr("screener limit must be 1..=1000");
        }
        Ok(Self {
            universe: p.universe,
            filters: p.filters,
            sort_by: p.sort_by,
            sort_desc: p.sort_desc,
            limit: p.limit,
        })
    }

    /// Universe expression, if any.
    #[must_use]
    pub fn universe(&self) -> Option<&UniverseExpr> {
        self.universe.as_ref()
    }

    /// Filter rules.
    #[must_use]
    pub fn filters(&self) -> &[ScreenerFilterRule] {
        &self.filters
    }

    /// Sort field key, if any.
    #[must_use]
    pub fn sort_by(&self) -> Option<&str> {
        self.sort_by.as_deref()
    }

    /// Whether sort is descending.
    #[must_use]
    pub fn sort_desc(&self) -> bool {
        self.sort_desc
    }

    /// Row limit, if any.
    #[must_use]
    pub fn limit(&self) -> Option<u32> {
        self.limit
    }
}

/// Parameterized native UI panel hydration target.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(tag = "panel", rename_all = "snake_case", deny_unknown_fields)]
pub enum NativePanelHydration {
    /// Hydrate a live editable `ScreenerTabContent` tab with query pills and pre-computed rows.
    Screener {
        /// Canonical screener query.
        query: ScreenerQuerySpec,
        /// Server-minted `ArtifactId` containing pre-computed scan rows (avoids duplicate scan).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        preload_artifact_id: Option<String>,
    },
    /// Hydrate a `ChartCanvas` tab with an optional overlay `ArtifactId`.
    Chart {
        /// Target instrument.
        instrument: InstrumentId,
        /// Server-minted `ArtifactId` for chart overlay markers/series.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        overlay_artifact_id: Option<String>,
    },
    /// Hydrate a portfolio view.
    Portfolio {
        /// Optional portfolio identifier.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        portfolio_id: Option<String>,
    },
}

/// Unvalidated parts of a [`CenterPaneSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CenterPaneSpecParts {
    /// Stable pane identifier (1..=64).
    pub pane_id: String,
    /// Tab / pane title (1..=128).
    pub title: String,
    /// Server-minted `ArtifactId` reference (1..=128).
    #[serde(default)]
    pub artifact_id: Option<String>,
    /// Optional native panel hydration descriptor.
    #[serde(default)]
    pub native_hydration: Option<NativePanelHydration>,
    /// Data provenance for this pane.
    pub provenance: Provenance,
}

/// One projected pane in the Middle (`center`) Dockview column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "CenterPaneSpecParts", deny_unknown_fields)]
pub struct CenterPaneSpec {
    pane_id: String,
    title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    artifact_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    native_hydration: Option<NativePanelHydration>,
    provenance: Provenance,
}

impl TryFrom<CenterPaneSpecParts> for CenterPaneSpec {
    type Error = CoreError;

    fn try_from(p: CenterPaneSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl CenterPaneSpec {
    /// Validate and build a center pane specification.
    ///
    /// # Errors
    /// `CoreError::Validation` if neither `artifact_id` nor `native_hydration` is set,
    /// or on invalid identifier/title lengths.
    pub fn try_new(p: CenterPaneSpecParts) -> Result<Self, CoreError> {
        check_len("pane_id", &p.pane_id, 1, 64)?;
        check_len("pane title", &p.title, 1, 128)?;
        if p.artifact_id.is_none() && p.native_hydration.is_none() {
            return verr("center pane must specify artifact_id or native_hydration");
        }
        if let Some(id) = &p.artifact_id {
            check_len("artifact_id", id, 1, 128)?;
        }
        Ok(Self {
            pane_id: p.pane_id,
            title: p.title,
            artifact_id: p.artifact_id,
            native_hydration: p.native_hydration,
            provenance: p.provenance,
        })
    }

    /// Stable pane identifier.
    #[must_use]
    pub fn pane_id(&self) -> &str {
        &self.pane_id
    }

    /// Tab / pane title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Server-minted `ArtifactId` reference, if any.
    #[must_use]
    pub fn artifact_id(&self) -> Option<&str> {
        self.artifact_id.as_deref()
    }

    /// Native panel hydration descriptor, if any.
    #[must_use]
    pub fn native_hydration(&self) -> Option<&NativePanelHydration> {
        self.native_hydration.as_ref()
    }

    /// Provenance.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}

/// Kind of tab inside the Right Dockview column.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum RightDockTabKind {
    /// Compact symbol-driving screener result list.
    ScreenResults,
    /// Staged Dhan basket approval & push card.
    BasketPush,
    /// Quiet deterministic calculation inspector.
    CalcInspector,
}

/// Unvalidated parts of a [`RightDockTabSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RightDockTabSpecParts {
    /// Stable tab identifier (1..=64).
    pub tab_id: String,
    /// Tab kind.
    pub kind: RightDockTabKind,
    /// Tab title (1..=128).
    pub title: String,
    /// Server-minted `ArtifactId` reference (1..=128).
    pub artifact_id: String,
    /// Data provenance.
    pub provenance: Provenance,
}

/// One tab projected into the Right Dockview column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "RightDockTabSpecParts", deny_unknown_fields)]
pub struct RightDockTabSpec {
    tab_id: String,
    kind: RightDockTabKind,
    title: String,
    artifact_id: String,
    provenance: Provenance,
}

impl TryFrom<RightDockTabSpecParts> for RightDockTabSpec {
    type Error = CoreError;

    fn try_from(p: RightDockTabSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl RightDockTabSpec {
    /// Validate and build a right-dock tab spec.
    ///
    /// # Errors
    /// `CoreError::Validation` on invalid identifier/title/artifact_id lengths.
    pub fn try_new(p: RightDockTabSpecParts) -> Result<Self, CoreError> {
        check_len("tab_id", &p.tab_id, 1, 64)?;
        check_len("tab title", &p.title, 1, 128)?;
        check_len("artifact_id", &p.artifact_id, 1, 128)?;
        Ok(Self {
            tab_id: p.tab_id,
            kind: p.kind,
            title: p.title,
            artifact_id: p.artifact_id,
            provenance: p.provenance,
        })
    }

    /// Stable tab identifier.
    #[must_use]
    pub fn tab_id(&self) -> &str {
        &self.tab_id
    }

    /// Tab kind.
    #[must_use]
    pub fn kind(&self) -> RightDockTabKind {
        self.kind
    }

    /// Tab title.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Server-minted `ArtifactId`.
    #[must_use]
    pub fn artifact_id(&self) -> &str {
        &self.artifact_id
    }

    /// Provenance.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}

/// Unvalidated parts of a [`RightInspectorSpec`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RightInspectorSpecParts {
    /// Tabs to mount in the right column (1..=12).
    pub tabs: Vec<RightDockTabSpec>,
    /// Optional tab id to activate.
    #[serde(default)]
    pub active_tab_id: Option<String>,
}

/// Multi-tab specification for the Right Dockview column.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "RightInspectorSpecParts", deny_unknown_fields)]
pub struct RightInspectorSpec {
    tabs: Vec<RightDockTabSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    active_tab_id: Option<String>,
}

impl TryFrom<RightInspectorSpecParts> for RightInspectorSpec {
    type Error = CoreError;

    fn try_from(p: RightInspectorSpecParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl RightInspectorSpec {
    /// Validate and build a right-inspector specification.
    ///
    /// # Errors
    /// `CoreError::Validation` on empty/oversize tab list or unknown `active_tab_id`.
    pub fn try_new(p: RightInspectorSpecParts) -> Result<Self, CoreError> {
        if p.tabs.is_empty() || p.tabs.len() > MAX_RIGHT_TABS {
            return verr(format!("right tabs must number 1..={MAX_RIGHT_TABS}"));
        }
        if let Some(active) = &p.active_tab_id
            && !p.tabs.iter().any(|t| t.tab_id == *active)
        {
            return verr("active_tab_id must match one of the right tabs");
        }
        Ok(Self {
            tabs: p.tabs,
            active_tab_id: p.active_tab_id,
        })
    }

    /// Projected tabs.
    #[must_use]
    pub fn tabs(&self) -> &[RightDockTabSpec] {
        &self.tabs
    }

    /// Active tab id, if any.
    #[must_use]
    pub fn active_tab_id(&self) -> Option<&str> {
        self.active_tab_id.as_deref()
    }
}

/// Unvalidated parts of a [`WorkspaceProjection`].
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceProjectionParts {
    /// Unique projection identifier for deduplication across ACP and `/api/v2/stream` (1..=64).
    pub projection_id: String,
    /// Optional agent turn identifier (1..=64).
    #[serde(default)]
    pub turn_id: Option<String>,
    /// Layout mode for the Middle column.
    #[serde(default)]
    pub center_layout: CenterLayoutMode,
    /// Panes to project into the Middle column (`0..=16`).
    #[serde(default)]
    pub center_panes: Vec<CenterPaneSpec>,
    /// Visual mode for the Right column (defaults to `Collapsed`).
    #[serde(default)]
    pub right_mode: RightColumnMode,
    /// Focus policy for the Right column (defaults to `PreserveCollapsed`).
    #[serde(default)]
    pub right_focus: RightFocusPolicy,
    /// Optional multi-tab right inspector specification.
    #[serde(default)]
    pub right_inspector: Option<RightInspectorSpec>,
    /// Provenance of the projection.
    pub provenance: Provenance,
}

/// Server-governed projection of `ArtifactId`s and native panels into the 3-column Web UI.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(try_from = "WorkspaceProjectionParts", deny_unknown_fields)]
pub struct WorkspaceProjection {
    projection_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    turn_id: Option<String>,
    #[serde(default)]
    center_layout: CenterLayoutMode,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    center_panes: Vec<CenterPaneSpec>,
    #[serde(default)]
    right_mode: RightColumnMode,
    #[serde(default)]
    right_focus: RightFocusPolicy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    right_inspector: Option<RightInspectorSpec>,
    provenance: Provenance,
}

impl TryFrom<WorkspaceProjectionParts> for WorkspaceProjection {
    type Error = CoreError;

    fn try_from(p: WorkspaceProjectionParts) -> Result<Self, Self::Error> {
        Self::try_new(p)
    }
}

impl WorkspaceProjection {
    /// Validate and build a workspace projection.
    ///
    /// # Errors
    /// `CoreError::Validation` on invalid lengths or exceeding [`MAX_CENTER_PANES`].
    pub fn try_new(p: WorkspaceProjectionParts) -> Result<Self, CoreError> {
        check_len("projection_id", &p.projection_id, 1, 64)?;
        if let Some(t) = &p.turn_id {
            check_len("turn_id", t, 1, 64)?;
        }
        if p.center_panes.len() > MAX_CENTER_PANES {
            return verr(format!("center_panes cannot exceed {MAX_CENTER_PANES}"));
        }
        Ok(Self {
            projection_id: p.projection_id,
            turn_id: p.turn_id,
            center_layout: p.center_layout,
            center_panes: p.center_panes,
            right_mode: p.right_mode,
            right_focus: p.right_focus,
            right_inspector: p.right_inspector,
            provenance: p.provenance,
        })
    }

    /// Unique projection identifier.
    #[must_use]
    pub fn projection_id(&self) -> &str {
        &self.projection_id
    }

    /// Agent turn identifier, if any.
    #[must_use]
    pub fn turn_id(&self) -> Option<&str> {
        self.turn_id.as_deref()
    }

    /// Middle column layout mode.
    #[must_use]
    pub fn center_layout(&self) -> CenterLayoutMode {
        self.center_layout
    }

    /// Middle column panes.
    #[must_use]
    pub fn center_panes(&self) -> &[CenterPaneSpec] {
        &self.center_panes
    }

    /// Right column mode.
    #[must_use]
    pub fn right_mode(&self) -> RightColumnMode {
        self.right_mode
    }

    /// Right column focus policy.
    #[must_use]
    pub fn right_focus(&self) -> RightFocusPolicy {
        self.right_focus
    }

    /// Right column multi-tab inspector, if any.
    #[must_use]
    pub fn right_inspector(&self) -> Option<&RightInspectorSpec> {
        self.right_inspector.as_ref()
    }

    /// Provenance.
    #[must_use]
    pub fn provenance(&self) -> &Provenance {
        &self.provenance
    }
}
