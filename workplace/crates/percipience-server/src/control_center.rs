use crate::state::{
    AppState, MintedLicense, RemoteCommand, WorkspaceComplianceSnapshot,
};
use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use percipience_fleet::HeartbeatPacket;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct HeartbeatIngestRequest {
    #[serde(flatten)]
    pub packet: HeartbeatPacket,
    pub compliance: Option<WorkspaceComplianceSnapshot>,
}

#[derive(Deserialize)]
pub struct DispatchCommandRequest {
    pub target_node_id: String,
    pub action: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Deserialize)]
pub struct ImportLicenseRequest {
    pub license_id: String,
    pub tenant_id: String,
    pub tier: String,
    pub max_seats: u32,
    pub signature: String,
}

pub async fn fleet_heartbeat_handler(
    State(state): State<AppState>,
    Json(req): Json<HeartbeatIngestRequest>,
) -> Json<Value> {
    let node_id = req.packet.node_id.clone();
    {
        let mut fleet = state.fleet.lock().unwrap();
        fleet.ingest_heartbeat(req.packet);
    }
    if let Some(snap) = req.compliance {
        state
            .compliance_snapshots
            .lock()
            .unwrap()
            .insert(node_id.clone(), snap);
    }

    // Pull-based command delivery: return any queued commands for this node
    let queued = state
        .pending_commands
        .lock()
        .unwrap()
        .remove(&node_id)
        .unwrap_or_default();

    state.record_event(
        "control-center",
        "heartbeat_ingested",
        format!("Heartbeat from '{}' (dispatched {} queued cmds)", node_id, queued.len()),
    );

    Json(json!({
        "status": "INGESTED",
        "node_id": node_id,
        "queued_commands": queued,
    }))
}

pub async fn fleet_nodes_handler(State(state): State<AppState>) -> Json<Value> {
    let mut fleet = state.fleet.lock().unwrap();
    fleet.evaluate_liveness();
    let report = fleet.generate_report();
    let mut nodes = Vec::new();
    for status in [
        percipience_fleet::FleetNodeStatus::Healthy,
        percipience_fleet::FleetNodeStatus::Healing,
        percipience_fleet::FleetNodeStatus::Offline,
        percipience_fleet::FleetNodeStatus::Quarantined,
    ] {
        for node in fleet.nodes_with_status(&status) {
            nodes.push(node.clone());
        }
    }
    Json(json!({
        "summary": report,
        "nodes": nodes,
    }))
}

pub async fn fleet_compliance_handler(State(state): State<AppState>) -> Json<Value> {
    let snapshots: Vec<_> = state
        .compliance_snapshots
        .lock()
        .unwrap()
        .values()
        .cloned()
        .collect();
    let total = snapshots.len();
    let compliant = snapshots
        .iter()
        .filter(|s| s.headers_uniform && s.rulesync_clean && s.parity_score >= 0.95)
        .count();
    Json(json!({
        "total_workspaces": total,
        "fully_compliant": compliant,
        "workspaces": snapshots,
    }))
}

pub async fn fleet_dispatch_handler(
    State(state): State<AppState>,
    Json(req): Json<DispatchCommandRequest>,
) -> (StatusCode, Json<Value>) {
    let nonce = Uuid::new_v4().to_string();
    let payload = format!("{}:{}:{}", req.target_node_id, req.action, nonce);
    let signature = state.sign_payload(&payload);
    let cmd = RemoteCommand {
        command_id: Uuid::new_v4().to_string(),
        target_node_id: req.target_node_id.clone(),
        action: req.action.clone(),
        args: req.args,
        nonce,
        issued_at: Utc::now(),
        signature,
    };
    state
        .pending_commands
        .lock()
        .unwrap()
        .entry(req.target_node_id.clone())
        .or_default()
        .push(cmd.clone());
    state.record_event(
        "control-center",
        "command_queued",
        format!("Queued '{}' for node '{}'", cmd.action, cmd.target_node_id),
    );
    (StatusCode::ACCEPTED, Json(json!({ "queued": cmd })))
}

pub async fn import_license_handler(
    State(state): State<AppState>,
    Json(req): Json<ImportLicenseRequest>,
) -> Json<Value> {
    let lic = MintedLicense {
        license_id: req.license_id,
        tenant_id: req.tenant_id,
        tier: req.tier,
        max_seats: req.max_seats,
        issued_at: Utc::now(),
        revoked: false,
        signature: req.signature,
    };
    state.imported_licenses.lock().unwrap().push(lic.clone());
    state.record_event(
        "control-center",
        "license_imported",
        format!("Imported offline license '{}' for '{}'", lic.license_id, lic.tenant_id),
    );
    Json(json!({ "imported": true, "license": lic }))
}

pub async fn list_imported_licenses_handler(State(state): State<AppState>) -> Json<Value> {
    let licenses = state.imported_licenses.lock().unwrap().clone();
    Json(json!({ "licenses": licenses }))
}
