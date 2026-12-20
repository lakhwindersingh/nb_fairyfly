use crate::auth;
use crate::state::{
    AppState, MintedLicense, RemoteCommand, WorkspaceComplianceSnapshot,
};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
    Json,
};
use chrono::Utc;
use percipience_fleet::{FleetNodeStatus, HeartbeatPacket};
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

#[derive(Deserialize)]
pub struct HeartbeatIngestRequest {
    #[serde(flatten)]
    pub packet: HeartbeatPacket,
    pub compliance: Option<WorkspaceComplianceSnapshot>,
    /// Optional signed .nblic attached by the node so Control Center can
    /// self-heal its tenant license registry after a stateless cold start.
    #[serde(default)]
    pub license: Option<MintedLicense>,
    /// Optional mounted .nb/plan DAG metadata pushed from the local node.
    #[serde(default)]
    pub plan_dag: Option<Value>,
    #[serde(default)]
    pub plan_headers: Option<Value>,
    /// Optional token_savings_ledger.yaml summary pushed from the local node.
    #[serde(default)]
    pub token_summary: Option<Value>,
}

#[derive(Deserialize)]
pub struct DispatchCommandRequest {
    #[serde(default)]
    pub tenant_id: String,
    pub target_node_id: String,
    pub action: String,
    #[serde(default)]
    pub args: Value,
}

#[derive(Deserialize, Default)]
pub struct TenantFilter {
    pub tenant_id: Option<String>,
}

fn find_license(state: &AppState, license_id: &str) -> Option<MintedLicense> {
    if let Some(l) = state
        .imported_licenses
        .lock()
        .unwrap()
        .iter()
        .find(|l| l.license_id == license_id)
        .cloned()
    {
        return Some(l);
    }
    state
        .minted_licenses
        .lock()
        .unwrap()
        .iter()
        .find(|l| l.license_id == license_id)
        .cloned()
}

pub async fn fleet_heartbeat_handler(
    State(state): State<AppState>,
    Json(req): Json<HeartbeatIngestRequest>,
) -> (StatusCode, Json<Value>) {
    let node_id = req.packet.node_id.clone();
    let tenant_id = req.packet.tenant_id.clone();
    let license_id = req.packet.license_id.clone();

    let has_imported_licenses = !state.imported_licenses.lock().unwrap().is_empty();
    if has_imported_licenses || !license_id.is_empty() {
        let lic = match find_license(&state, &license_id) {
            Some(l) => l,
            None => {
                // Self-heal on stateless cold starts if the node attached a valid signed .nblic
                if let Some(attached) = req.license.clone() {
                    if attached.license_id == license_id
                        && attached.tenant_id == tenant_id
                        && state.verify_license(&attached).is_ok()
                    {
                        state.imported_licenses.lock().unwrap().push(attached.clone());
                        state.record_event(
                            "control-center",
                            "license_auto_registered",
                            format!("Self-healed license '{}' for '{}'", attached.license_id, attached.tenant_id),
                        );
                        attached
                    } else {
                        return (
                            StatusCode::FORBIDDEN,
                            Json(json!({
                                "error": "TENANT_ISOLATION_VIOLATION",
                                "detail": "Attached license failed verification"
                            })),
                        );
                    }
                } else {
                    return (
                        StatusCode::FORBIDDEN,
                        Json(json!({
                            "error": "TENANT_ISOLATION_VIOLATION",
                            "detail": "Unknown license_id for Control Center"
                        })),
                    );
                }
            }
        };
        if lic.tenant_id != tenant_id {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error": "TENANT_ISOLATION_VIOLATION",
                    "detail": "Packet tenant_id does not match license tenant_id"
                })),
            );
        }
        if let Err(code) = state.verify_license(&lic) {
            return (StatusCode::FORBIDDEN, Json(json!({ "error": code })));
        }
        let fleet = state.fleet.lock().unwrap();
        let is_existing = fleet.has_node_for_tenant(&tenant_id, &node_id);
        if !is_existing && fleet.tenant_node_count(&tenant_id) >= lic.max_seats as usize {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({
                    "error": "SEAT_QUOTA_EXCEEDED",
                    "max_seats": lic.max_seats,
                    "tenant_id": tenant_id
                })),
            );
        }
    }

    {
        let mut fleet = state.fleet.lock().unwrap();
        let _ = fleet.ingest_heartbeat(req.packet);
    }
    let key = AppState::tenant_node_key(&tenant_id, &node_id);
    if let Some(mut snap) = req.compliance {
        if snap.tenant_id.is_empty() {
            snap.tenant_id = tenant_id.clone();
        }
        state.compliance_snapshots.lock().unwrap().insert(key.clone(), snap);
    }
    if let Some(dag) = req.plan_dag {
        state.node_plan_dags.lock().unwrap().insert(key.clone(), dag);
    }
    if let Some(hdrs) = req.plan_headers {
        state.node_plan_headers.lock().unwrap().insert(key.clone(), hdrs);
    }
    if let Some(tok) = req.token_summary {
        state.node_token_summaries.lock().unwrap().insert(key.clone(), tok);
    }

    // Pull-based command delivery: return any queued commands for this (tenant_id, node_id)
    let queued = state
        .pending_commands
        .lock()
        .unwrap()
        .remove(&key)
        .unwrap_or_default();

    state.record_event(
        "control-center",
        "heartbeat_ingested",
        format!(
            "Heartbeat from '{}' (tenant='{}', dispatched {} queued cmds)",
            node_id,
            if tenant_id.is_empty() { "default" } else { &tenant_id },
            queued.len()
        ),
    );
    state.persist_tenant(&tenant_id);

    (
        StatusCode::OK,
        Json(json!({
            "status": "INGESTED",
            "tenant_id": tenant_id,
            "node_id": node_id,
            "queued_commands": queued,
        })),
    )
}

pub async fn fleet_nodes_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<TenantFilter>,
) -> (StatusCode, Json<Value>) {
    let (_ctx, scoped_tid) = match auth::authorize_tenant(&state, &headers, filter.tenant_id.as_deref()) {
        Ok(res) => res,
        Err(err) => return err,
    };

    let mut fleet = state.fleet.lock().unwrap();
    fleet.evaluate_liveness();
    if let Some(ref tid) = scoped_tid {
        let report = fleet.generate_report_for_tenant(tid);
        let nodes: Vec<_> = fleet.nodes_for_tenant(tid).into_iter().cloned().collect();
        return (
            StatusCode::OK,
            Json(json!({
                "tenant_id": tid,
                "summary": report,
                "nodes": nodes,
            })),
        );
    }
    let report = fleet.generate_report();
    let mut nodes = Vec::new();
    for status in [
        FleetNodeStatus::Healthy,
        FleetNodeStatus::Healing,
        FleetNodeStatus::Offline,
        FleetNodeStatus::Quarantined,
    ] {
        for node in fleet.nodes_with_status(&status) {
            nodes.push(node.clone());
        }
    }
    (
        StatusCode::OK,
        Json(json!({
            "summary": report,
            "nodes": nodes,
        })),
    )
}

pub async fn fleet_compliance_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<TenantFilter>,
) -> (StatusCode, Json<Value>) {
    let (_ctx, scoped_tid) = match auth::authorize_tenant(&state, &headers, filter.tenant_id.as_deref()) {
        Ok(res) => res,
        Err(err) => return err,
    };

    let snapshots: Vec<_> = state
        .compliance_snapshots
        .lock()
        .unwrap()
        .values()
        .filter(|s| match &scoped_tid {
            Some(tid) => &s.tenant_id == tid,
            None => true,
        })
        .cloned()
        .collect();
    let total = snapshots.len();
    let compliant = snapshots
        .iter()
        .filter(|s| s.headers_uniform && s.rulesync_clean && s.parity_score >= 0.95)
        .count();
    (
        StatusCode::OK,
        Json(json!({
            "total_workspaces": total,
            "fully_compliant": compliant,
            "workspaces": snapshots,
        })),
    )
}

pub async fn fleet_dispatch_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<DispatchCommandRequest>,
) -> (StatusCode, Json<Value>) {
    let (_ctx, scoped_tid) = match auth::authorize_tenant(
        &state,
        &headers,
        if req.tenant_id.is_empty() { None } else { Some(req.tenant_id.as_str()) },
    ) {
        Ok(res) => res,
        Err(err) => return err,
    };
    let effective_tid = scoped_tid.unwrap_or_else(|| req.tenant_id.clone());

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
    let key = AppState::tenant_node_key(&effective_tid, &req.target_node_id);
    state
        .pending_commands
        .lock()
        .unwrap()
        .entry(key)
        .or_default()
        .push(cmd.clone());
    state.record_event(
        "control-center",
        "command_queued",
        format!(
            "Queued '{}' for node '{}' (tenant='{}')",
            cmd.action,
            cmd.target_node_id,
            if effective_tid.is_empty() { "default" } else { &effective_tid }
        ),
    );
    state.persist_tenant(&effective_tid);
    (StatusCode::ACCEPTED, Json(json!({ "queued": cmd })))
}

pub async fn import_license_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(lic): Json<MintedLicense>,
) -> (StatusCode, Json<Value>) {
    if let Err(err) = auth::authorize_tenant(&state, &headers, Some(&lic.tenant_id)) {
        return err;
    }
    if let Err(code) = state.verify_license(&lic) {
        return (StatusCode::FORBIDDEN, Json(json!({ "error": code })));
    }
    state.imported_licenses.lock().unwrap().push(lic.clone());
    state.record_event(
        "control-center",
        "license_imported",
        format!("Imported license '{}' for '{}'", lic.license_id, lic.tenant_id),
    );
    state.persist_tenant(&lic.tenant_id);
    (
        StatusCode::OK,
        Json(json!({ "imported": true, "license": lic })),
    )
}

pub async fn list_imported_licenses_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<TenantFilter>,
) -> (StatusCode, Json<Value>) {
    let (_ctx, scoped_tid) = match auth::authorize_tenant(&state, &headers, filter.tenant_id.as_deref()) {
        Ok(res) => res,
        Err(err) => return err,
    };
    let licenses: Vec<_> = state
        .imported_licenses
        .lock()
        .unwrap()
        .iter()
        .filter(|l| match &scoped_tid {
            Some(tid) => &l.tenant_id == tid,
            None => true,
        })
        .cloned()
        .collect();
    (StatusCode::OK, Json(json!({ "licenses": licenses })))
}

/// Auto-imports verified `.nblic` / `.json` license files from a directory on startup.
pub fn load_licenses_from_dir(state: &AppState, dir: &std::path::Path) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut loaded = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        if ext != "nblic" && ext != "json" {
            continue;
        }
        if let Ok(raw) = std::fs::read_to_string(&path) {
            if let Ok(lic) = serde_json::from_str::<MintedLicense>(&raw) {
                if state.verify_license(&lic).is_ok() {
                    state.imported_licenses.lock().unwrap().push(lic.clone());
                    state.record_event(
                        "control-center",
                        "license_auto_imported",
                        format!("Auto-imported '{}' from {:?}", lic.license_id, path),
                    );
                    loaded += 1;
                }
            }
        }
    }
    loaded
}
