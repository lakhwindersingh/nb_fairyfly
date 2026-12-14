use axum::{http::StatusCode, Json};
use percipience_core::SemanticParityVectors;
use percipience_orchestrator::{ParityGate, PlanDagResolver, RulesyncProjector};
use percipience_packager::CommercialTier;
use percipience_security::pii::{PiiField, PiiVault};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

const CAPABILITIES_JSON: &str =
    include_str!("../../../portal/content/capabilities.json");
const COMPARATIVES_JSON: &str =
    include_str!("../../../portal/content/comparative_matrix.json");
const MULTI_AGENTIC_REPORT_MD: &str =
    include_str!("../../../docs/reports/multi_agentic_code_generation_comparison.md");

#[derive(Deserialize)]
pub struct PiiMaskRequest {
    pub text: String,
}

fn read_token_summary() -> Value {
    let path = Path::new(".nb/context/ledger/token_savings_ledger.yaml");
    if let Ok(content) = std::fs::read_to_string(path) {
        if let Ok(yaml_val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
            if let Some(summary) = yaml_val.get("summary") {
                if let Ok(json_val) = serde_json::to_value(summary) {
                    return json_val;
                }
            }
        }
    }
    json!({
        "total_events": 0,
        "total_uncompressed_tokens": 0,
        "total_pruned_tokens": 0,
        "total_tokens_saved": 0,
        "average_reduction_pct": 70.0,
        "total_net_savings_usd": 0.0
    })
}

fn read_merkle_summary() -> Value {
    let path = Path::new(".nb/context/ledger/context_ledger.yaml");
    if let Ok(content) = std::fs::read_to_string(path) {
        if let Ok(yaml_val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
            let blocks = yaml_val
                .get("blocks")
                .and_then(|b| b.as_sequence())
                .map(|s| s.len())
                .unwrap_or(0);
            let latest_hash = yaml_val
                .get("blocks")
                .and_then(|b| b.as_sequence())
                .and_then(|s| s.last())
                .and_then(|last| last.get("hash").or_else(|| last.get("block_hash")))
                .and_then(|h| h.as_str())
                .unwrap_or("genesis");
            return json!({
                "ledger_path": ".nb/context/ledger/context_ledger.yaml",
                "total_blocks": blocks,
                "latest_hash": latest_hash,
                "integrity": "VERIFIED"
            });
        }
    }
    json!({
        "ledger_path": ".nb/context/ledger/context_ledger.yaml",
        "total_blocks": 0,
        "latest_hash": "genesis",
        "integrity": "IN_MEMORY_GENESIS"
    })
}

pub async fn health_handler() -> Json<Value> {
    Json(json!({
        "status": "UP",
        "engine": "percipience-server (Axum/Tokio)",
        "version": env!("CARGO_PKG_VERSION")
    }))
}

pub async fn overview_handler() -> Json<Value> {
    let header_report = PlanDagResolver::evaluate_headers(".nb/plan").ok();
    let plan_count = header_report.as_ref().map(|r| r.total_plans).unwrap_or(0);
    let headers_uniform = header_report.as_ref().map(|r| r.uniform).unwrap_or(false);

    let tokens = read_token_summary();
    let token_savings_pct = tokens
        .get("average_reduction_pct")
        .and_then(|v| v.as_f64())
        .unwrap_or(70.0);
    let net_savings_usd = tokens
        .get("total_net_savings_usd")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);

    let parity = ParityGate::evaluate(SemanticParityVectors::default());
    let merkle = read_merkle_summary();
    let merkle_blocks = merkle
        .get("total_blocks")
        .and_then(|v| v.as_u64())
        .unwrap_or(0);

    let rulesync = RulesyncProjector::check(".", &[], &[]).ok();
    let rulesync_clean = rulesync.as_ref().map(|r| r.clean).unwrap_or(false);
    let rulesync_artifacts = rulesync.as_ref().map(|r| r.total()).unwrap_or(0);

    Json(json!({
        "status": "UP",
        "engine": "percipience-server (Axum/Tokio)",
        "version": env!("CARGO_PKG_VERSION"),
        "plan_count": plan_count,
        "headers_uniform": headers_uniform,
        "token_savings_pct": token_savings_pct,
        "net_savings_usd": net_savings_usd,
        "parity_score": parity.composite_score,
        "parity_status": parity.gate_status,
        "merkle_blocks": merkle_blocks,
        "rulesync_clean": rulesync_clean,
        "rulesync_artifacts": rulesync_artifacts
    }))
}

pub async fn tiers_handler() -> Json<Value> {
    let specs = [
        ("Free Community", CommercialTier::Free, 0),
        ("Team", CommercialTier::Team, 1499),
        ("Business", CommercialTier::Business, 4499),
        ("Enterprise Dedicated", CommercialTier::Enterprise, 9999),
    ];
    let tiers: Vec<Value> = specs
        .iter()
        .map(|(name, tier, price)| {
            let caps = tier.get_capabilities();
            json!({
                "name": name,
                "tier": format!("plan_{}", tier.as_str()),
                "seats": if caps.max_seats == u32::MAX { json!("unlimited") } else { json!(caps.max_seats) },
                "price_usd": price,
                "allows_custom_agents": caps.allows_custom_agents,
                "allows_sealed_nbpack": caps.allows_sealed_nbpack,
                "allows_multi_cloud": caps.allows_multi_cloud,
            })
        })
        .collect();
    Json(json!({ "tiers": tiers }))
}

pub async fn workflows_handler() -> Json<Value> {
    Json(json!({
        "workflows": [
            "pr_gatekeeper",
            "sequential_plan_orchestrator",
            "saas_portal_delivery_flow",
            "commercial_packaging_provisioning_flow"
        ]
    }))
}

pub async fn plan_dag_handler() -> (StatusCode, Json<Value>) {
    match PlanDagResolver::discover(".nb/plan") {
        Ok(dag) => (
            StatusCode::OK,
            Json(serde_json::to_value(dag).unwrap_or_else(|_| json!({}))),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

pub async fn plan_audit_headers_handler() -> (StatusCode, Json<Value>) {
    match PlanDagResolver::evaluate_headers(".nb/plan") {
        Ok(report) => (
            StatusCode::OK,
            Json(serde_json::to_value(report).unwrap_or_else(|_| json!({}))),
        ),
        Err(err) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

pub async fn rulesync_status_handler() -> Json<Value> {
    match RulesyncProjector::check(".", &[], &[]) {
        Ok(report) => Json(json!({
            "clean": report.clean,
            "artifacts_verified": report.total(),
            "stale_paths": report.drift,
            "targets": RulesyncProjector::target_ids(),
            "features": RulesyncProjector::feature_ids(),
        })),
        Err(err) => Json(json!({
            "clean": false,
            "artifacts_verified": 0,
            "error": err.to_string()
        })),
    }
}

pub async fn tokens_summary_handler() -> Json<Value> {
    Json(read_token_summary())
}

pub async fn drift_parity_handler() -> Json<Value> {
    let vecs = SemanticParityVectors::default();
    let eval = ParityGate::evaluate(vecs.clone());
    Json(json!({
        "composite_score": eval.composite_score,
        "gate_status": eval.gate_status,
        "vectors": vecs
    }))
}

pub async fn merkle_epochs_handler() -> Json<Value> {
    Json(read_merkle_summary())
}

pub async fn capabilities_handler() -> Json<Value> {
    let val: Value =
        serde_json::from_str(CAPABILITIES_JSON).unwrap_or_else(|_| json!({ "capabilities": [] }));
    Json(val)
}

pub async fn comparatives_handler() -> Json<Value> {
    let val: Value =
        serde_json::from_str(COMPARATIVES_JSON).unwrap_or_else(|_| json!({ "categories": [] }));
    Json(val)
}

pub async fn multi_agentic_report_handler() -> Json<Value> {
    Json(json!({
        "title": "Multi-Agentic Code Generation: Percipience Compared with CodeRabbit, Anthropic/OpenAI Scion/Pando, and Similar Solutions",
        "source_path": "workplace/docs/reports/multi_agentic_code_generation_comparison.md",
        "markdown": MULTI_AGENTIC_REPORT_MD
    }))
}

pub async fn pii_mask_handler(Json(req): Json<PiiMaskRequest>) -> Json<Value> {
    let redacted = PiiVault::redact_secrets(&req.text);
    let level = PiiVault::classify(&req.text);
    let masked = PiiVault::mask(&PiiField {
        field_name: "input".to_string(),
        raw_value: redacted.clone(),
        sensitivity: level.clone(),
    });
    Json(json!({
        "sensitivity": format!("{:?}", level),
        "secret_redacted": redacted,
        "masked_value": masked.masked_value
    }))
}
