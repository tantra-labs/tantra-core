//! Deterministic wire JSON Schema for the research contracts (trade plan,
//! screener, dossier) moved out of `tantra-core` (plan 0026 Phase 1.1).

use schemars::r#gen::{SchemaGenerator, SchemaSettings};
use serde_json::{Map, Value};

use crate::*;

/// Registers every research wire type with `generator`.
pub fn register_all(generator: &mut SchemaGenerator) {
    generator.subschema_for::<AccumulationFlag>();
    generator.subschema_for::<AccumulationKind>();
    generator.subschema_for::<BreakevenTrigger>();
    generator.subschema_for::<CandidateTradeSpec>();
    generator.subschema_for::<CashFlowProjectionSummary>();
    generator.subschema_for::<ClassificationFilter>();
    generator.subschema_for::<DossierId>();
    generator.subschema_for::<EntryRule>();
    generator.subschema_for::<FilterOp>();
    generator.subschema_for::<InstrumentWeight>();
    generator.subschema_for::<LogicalOp>();
    generator.subschema_for::<MaKind>();
    generator.subschema_for::<MarginalCorrelation>();
    generator.subschema_for::<MetricDefinition>();
    generator.subschema_for::<MetricKeySpec>();
    generator.subschema_for::<MetricRef>();
    generator.subschema_for::<PayoffCurveSpec>();
    generator.subschema_for::<PayoffPoint>();
    generator.subschema_for::<PlanSubject>();
    generator.subschema_for::<PlannedTarget>();
    generator.subschema_for::<PlannerInputs>();
    generator.subschema_for::<PortfolioImpactDelta>();
    generator.subschema_for::<PredicateValue>();
    generator.subschema_for::<ProjectionPoint>();
    generator.subschema_for::<RelativeStat>();
    generator.subschema_for::<RelativeTo>();
    generator.subschema_for::<ResearchDossier>();
    generator.subschema_for::<ScreenerFilterGroup>();
    generator.subschema_for::<ScreenerFilterItem>();
    generator.subschema_for::<ScreenerFilterPredicate>();
    generator.subschema_for::<ScreenerRow>();
    generator.subschema_for::<ScreenerScanRequest>();
    generator.subschema_for::<ScreenerScanResponse>();
    generator.subschema_for::<SectorWeight>();
    generator.subschema_for::<SizingSpec>();
    generator.subschema_for::<SortSpec>();
    generator.subschema_for::<StopRule>();
    generator.subschema_for::<TargetLadder>();
    generator.subschema_for::<TargetLeg>();
    generator.subschema_for::<TargetTrigger>();
    generator.subschema_for::<TimeStop>();
    generator.subschema_for::<TradePlan>();
    generator.subschema_for::<TradePlanSpec>();
    generator.subschema_for::<TrailRule>();
    generator.subschema_for::<TrailSpec>();
    generator.subschema_for::<UseCaseKind>();
    generator.subschema_for::<VerificationReceipt>();
    generator.subschema_for::<VerificationStatus>();
}

/// Generates the draft-07 schema for the research wire types (definitions
/// sorted by name). Core types referenced by them are inlined as definitions too.
pub fn research_schema() -> Value {
    let mut generator = SchemaSettings::draft07().into_generator();
    register_all(&mut generator);
    let mut defs = Map::new();
    let mut sorted: Vec<(&String, &schemars::schema::Schema)> =
        generator.definitions().iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    for (name, schema) in sorted {
        defs.insert(
            name.clone(),
            serde_json::to_value(schema).unwrap_or(Value::Null),
        );
    }
    let mut root = Map::new();
    root.insert(
        "$schema".into(),
        Value::from("http://json-schema.org/draft-07/schema#"),
    );
    root.insert("title".into(), Value::from("tantra-research wire schema"));
    root.insert("definitions".into(), Value::Object(defs));
    Value::Object(root)
}
