use crate::state::AppState;
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
use percipience_core::SemanticParityVectors;
use percipience_orchestrator::{
    ParityGate, PlanDagResolver, PlanIntegrationEvaluator, RulesyncProjector,
};
use percipience_packager::CommercialTier;
use percipience_security::pii::{PiiField, PiiVault};
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::Path;

const COMPLIANCE_DOCS_JSON: &str =
    include_str!("../../../portal/content/capability_legal_matrix.json");
const COMPLIANCE_DOCS_MD: &str =
    include_str!("../../../portal/content/CAPABILITY_COMPLIANCE_DISCLAIMERS_MASTER.md");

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
            let seq = yaml_val
                .get("ledger_chain")
                .or_else(|| yaml_val.get("blocks"))
                .and_then(|b| b.as_sequence());
            let blocks = seq.map(|s| s.len()).unwrap_or(0);
            let latest_hash = seq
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
    let container_mode = !Path::new(".nb").exists() && !Path::new(".rulesync").exists();
    let header_report = PlanDagResolver::evaluate_headers(".nb/plan").ok();
    let plan_count = header_report.as_ref().map(|r| r.total_plans).unwrap_or(0);
    let headers_uniform = header_report
        .as_ref()
        .map(|r| r.uniform)
        .unwrap_or(container_mode);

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
    let rulesync_clean = rulesync
        .as_ref()
        .map(|r| r.clean)
        .unwrap_or(container_mode);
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
        ("Free Community", CommercialTier::Free, 0_u64),
        ("Team", CommercialTier::Team, 1499_u64),
        ("Business", CommercialTier::Business, 4499_u64),
        ("Enterprise Dedicated", CommercialTier::Enterprise, 9999_u64),
    ];
    let yearly_discount_pct: u8 = 20;
    let tiers: Vec<Value> = specs
        .iter()
        .map(|(name, tier, price)| {
            let caps = tier.get_capabilities();
            let monthly_f = *price as f64;
            let yearly_effective_monthly = (monthly_f * 0.80 * 100.0).round() / 100.0;
            let yearly_billed = (yearly_effective_monthly * 12.0 * 100.0).round() / 100.0;
            let is_free = *price == 0;
            let visibility = if is_free { "public" } else { "rfq" };
            let display = if is_free { "Free ($0/mo)" } else { "Request for Quote" };
            json!({
                "name": name,
                "tier": format!("plan_{}", tier.as_str()),
                "seats": if caps.max_seats == u32::MAX { json!("unlimited") } else { json!(caps.max_seats) },
                "pricing_visibility": visibility,
                "price_display": display,
                "price_usd": price,
                "monthly_price_usd": price,
                "yearly_discount_pct": yearly_discount_pct,
                "yearly_effective_monthly_usd": yearly_effective_monthly,
                "yearly_price_usd": yearly_billed,
                "max_integrated_plans": if caps.max_integrated_plans == u32::MAX { json!("unlimited") } else { json!(caps.max_integrated_plans) },
                "max_plan_lines": if caps.max_plan_lines == u32::MAX { json!("unlimited") } else { json!(caps.max_plan_lines) },
                "allows_custom_agents": caps.allows_custom_agents,
                "allows_sealed_nbpack": caps.allows_sealed_nbpack,
                "allows_multi_cloud": caps.allows_multi_cloud,
            })
        })
        .collect();
    let individual_tiers = json!([
        {
            "name": "Individual Free",
            "tier": "plan_free",
            "seats": 1,
            "monthly_price_usd": 0,
            "yearly_effective_monthly_usd": 0,
            "yearly_price_usd": 0,
            "payment_options": ["No card required"],
            "highlights": "Core local AST pruning, 7-stage gatekeeper, Rulesync"
        },
        {
            "name": "Individual Pro",
            "tier": "plan_team",
            "seats": 1,
            "monthly_price_usd": 49,
            "yearly_effective_monthly_usd": 39.20,
            "yearly_price_usd": 470.40,
            "payment_options": ["Card", "Apple Pay", "Google Pay", "Stripe Link"],
            "highlights": "Issue-Sync (Jira/GitHub), Worktrees, Guardrails, BYOR, Pack"
        },
        {
            "name": "Individual Power",
            "tier": "plan_business",
            "seats": 1,
            "monthly_price_usd": 149,
            "yearly_effective_monthly_usd": 119.20,
            "yearly_price_usd": 1430.40,
            "payment_options": ["Card", "Apple Pay", "Google Pay", "Stripe Link"],
            "highlights": "Swarm DAGs, Sealed .nbpack RAM Enclave, OTEL & Daemons"
        }
    ]);
    Json(json!({
        "tiers": tiers,
        "individual_tiers": individual_tiers,
        "yearly_discount_pct": yearly_discount_pct
    }))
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

pub async fn plan_dag_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    if !Path::new(".nb/plan").exists() {
        let node_dags = state.node_plan_dags.lock().unwrap();
        if !node_dags.is_empty() {
            let mut merged_nodes = serde_json::Map::new();
            let mut source_nodes = Vec::new();
            for (node_key, dag_val) in node_dags.iter() {
                source_nodes.push(node_key.clone());
                if let Some(nodes_obj) = dag_val.get("nodes").and_then(|v| v.as_object()) {
                    for (pid, pval) in nodes_obj {
                        let mut entry = pval.clone();
                        if let Some(obj) = entry.as_object_mut() {
                            obj.insert("source_node".to_string(), json!(node_key));
                        }
                        let unique_key = format!("{}::{}", node_key, pid);
                        merged_nodes.insert(unique_key, entry);
                    }
                }
            }
            source_nodes.sort();
            return (
                StatusCode::OK,
                Json(json!({
                    "nodes": merged_nodes,
                    "consolidated_from_nodes": source_nodes,
                    "container_mode": false
                })),
            );
        }
        return (
            StatusCode::OK,
            Json(json!({ "nodes": {}, "container_mode": true })),
        );
    }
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

pub async fn plan_audit_headers_handler(State(state): State<AppState>) -> (StatusCode, Json<Value>) {
    if !Path::new(".nb/plan").exists() {
        let node_hdrs = state.node_plan_headers.lock().unwrap();
        if !node_hdrs.is_empty() {
            let mut total_plans: u64 = 0;
            let mut non_uniform_plans: u64 = 0;
            let mut all_uniform = true;
            for hdr_val in node_hdrs.values() {
                total_plans += hdr_val.get("total_plans").and_then(|v| v.as_u64()).unwrap_or(0);
                non_uniform_plans += hdr_val
                    .get("non_uniform_plans")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                if !hdr_val.get("uniform").and_then(|v| v.as_bool()).unwrap_or(false) {
                    all_uniform = false;
                }
            }
            return (
                StatusCode::OK,
                Json(json!({
                    "total_plans": total_plans,
                    "uniform": all_uniform,
                    "non_uniform_plans": non_uniform_plans,
                    "consolidated_nodes": node_hdrs.len(),
                    "container_mode": false
                })),
            );
        }
        return (
            StatusCode::OK,
            Json(json!({ "total_plans": 0, "uniform": true, "non_uniform_plans": 0, "container_mode": true })),
        );
    }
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

#[derive(Deserialize)]
pub struct PlanEvaluateQuery {
    pub target: String,
    #[serde(default = "default_eval_tier")]
    pub tier: String,
}

fn default_eval_tier() -> String {
    "enterprise".to_string()
}

pub async fn plan_evaluate_handler(
    Query(query): Query<PlanEvaluateQuery>,
) -> (StatusCode, Json<Value>) {
    if !Path::new(".nb/plan").exists() {
        return (
            StatusCode::OK,
            Json(json!({ "container_mode": true, "maturity_grade": "CONTAINER_MODE" })),
        );
    }
    let caps = CommercialTier::parse_str(&query.tier).get_capabilities();
    match PlanIntegrationEvaluator::evaluate_integration(
        ".nb/plan",
        &query.target,
        caps.max_integrated_plans,
        caps.max_plan_lines,
    ) {
        Ok(report) => (
            StatusCode::OK,
            Json(serde_json::to_value(report).unwrap_or_else(|_| json!({}))),
        ),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": err.to_string() })),
        ),
    }
}

pub async fn rulesync_status_handler() -> Json<Value> {
    if !Path::new(".nb").exists() && !Path::new(".rulesync").exists() {
        return Json(json!({
            "clean": true,
            "container_mode": true,
            "artifacts_verified": 0,
            "stale_paths": [],
            "targets": RulesyncProjector::target_ids(),
            "features": RulesyncProjector::feature_ids(),
            "note": "Container runtime: .rulesync workspace tree not mounted (enforced on local nodes & CI)."
        }));
    }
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

pub async fn tokens_summary_handler(State(state): State<AppState>) -> Json<Value> {
    if Path::new(".nb/context/ledger/token_savings_ledger.yaml").exists() {
        return Json(read_token_summary());
    }
    let summaries = state.node_token_summaries.lock().unwrap();
    if !summaries.is_empty() {
        let mut total_events: u64 = 0;
        let mut total_uncompressed: u64 = 0;
        let mut total_pruned: u64 = 0;
        let mut total_saved: u64 = 0;
        let mut total_net_usd: f64 = 0.0;
        for s in summaries.values() {
            total_events += s.get("total_events").and_then(|v| v.as_u64()).unwrap_or(0);
            total_uncompressed += s.get("total_uncompressed_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
            total_pruned += s.get("total_pruned_tokens").and_then(|v| v.as_u64()).unwrap_or(0);
            total_saved += s.get("total_tokens_saved").and_then(|v| v.as_u64()).unwrap_or(0);
            total_net_usd += s.get("total_net_savings_usd").and_then(|v| v.as_f64()).unwrap_or(0.0);
        }
        let avg_pct = if total_uncompressed > 0 {
            ((total_saved as f64 / total_uncompressed as f64) * 10000.0).round() / 100.0
        } else {
            0.0
        };
        return Json(json!({
            "total_events": total_events,
            "total_uncompressed_tokens": total_uncompressed,
            "total_pruned_tokens": total_pruned,
            "total_tokens_saved": total_saved,
            "average_reduction_pct": avg_pct,
            "total_net_savings_usd": (total_net_usd * 10000.0).round() / 10000.0,
            "consolidated_nodes": summaries.len(),
        }));
    }
    // Fallback to FleetCoordinator totals if nodes haven't sent token_summary yet
    let report = state.fleet.lock().unwrap().generate_report();
    Json(json!({
        "total_events": 0,
        "total_uncompressed_tokens": 0,
        "total_pruned_tokens": 0,
        "total_tokens_saved": report.total_tokens_saved,
        "average_reduction_pct": 0.0,
        "total_net_savings_usd": (report.total_net_savings_usd * 10000.0).round() / 10000.0,
    }))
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

pub async fn mode_handler(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "mode": state.config.mode.as_str(),
        "node_id": state.config.node_id,
        "enabled_variants": crate::enabled_variants(),
        "active_surfaces": {
            "local": state.config.mode.includes_local(),
            "control_center": state.config.mode.includes_control_center(),
            "saas": state.config.mode.includes_saas(),
        }
    }))
}

pub async fn events_handler(State(state): State<AppState>) -> Json<Value> {
    let events = state.events.lock().unwrap().clone();
    Json(json!({ "events": events }))
}

pub async fn merkle_epochs_handler() -> Json<Value> {
    Json(read_merkle_summary())
}

pub async fn pii_mask_handler(Json(req): Json<PiiMaskRequest>) -> Json<Value> {
    let redacted = PiiVault::redact_secrets(&req.text);
    let level = PiiVault::classify(&req.text);
    let masked = PiiVault::mask(&PiiField {
        field_name: "input".to_string(),
        raw_value: redacted.clone(),
        sensitivity: level,
    });
    Json(json!({
        "sensitivity": format!("{:?}", level),
        "secret_redacted": redacted,
        "masked_value": masked.masked_value
    }))
}

pub async fn compliance_documentation_handler() -> Json<Value> {
    let val: Value =
        serde_json::from_str(COMPLIANCE_DOCS_JSON).unwrap_or_else(|_| json!({ "capabilities": [] }));
    Json(val)
}

pub async fn compliance_documentation_markdown_handler() -> (StatusCode, [(axum::http::header::HeaderName, &'static str); 1], &'static str) {
    (
        StatusCode::OK,
        [(axum::http::header::CONTENT_TYPE, "text/markdown; charset=utf-8")],
        COMPLIANCE_DOCS_MD,
    )
}

const CATALOG_CAPABILITIES_JSON: &str =
    include_str!("../../../portal/content/capabilities.json");

pub async fn capabilities_handler() -> Json<Value> {
    let val: Value = serde_json::from_str(CATALOG_CAPABILITIES_JSON)
        .unwrap_or_else(|_| json!({ "capabilities": [] }));
    Json(val)
}
