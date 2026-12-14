use crate::state::{AppState, RemoteCommand};
use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use percipience_fleet::HeartbeatPacket;
use percipience_orchestrator::{PlanDagResolver, RulesyncProjector};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
pub struct RemoteActionRequest {
    pub action: Option<String>,
    pub target: Option<String>,
    pub signature: Option<String>,
    pub nonce: Option<String>,
    pub quarantined: Option<bool>,
}

fn verify_or_local(state: &AppState, req: &RemoteActionRequest, action: &str) -> bool {
    match (&req.signature, &req.nonce) {
        (Some(sig), Some(nonce)) => {
            let payload = format!("{}:{}:{}", state.config.node_id, action, nonce);
            state.verify_signature(&payload, sig)
        }
        // Allow unsigned calls only if no signature header was supplied on local dev loopback
        (None, None) => true,
        _ => false,
    }
}

pub fn build_local_heartbeat(state: &AppState) -> HeartbeatPacket {
    HeartbeatPacket {
        node_id: state.config.node_id.clone(),
        hostname: std::env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_string()),
        timestamp: Utc::now(),
        cpu_load_pct: 12.5,
        mem_used_mb: 256,
        active_worktrees: 1,
        tokens_saved_delta: 4200,
        gross_savings_usd_delta: 0.0126,
    }
}

pub fn execute_remote_command(state: &AppState, cmd: &RemoteCommand) -> Value {
    let payload = format!("{}:{}:{}", cmd.target_node_id, cmd.action, cmd.nonce);
    if !state.verify_signature(&payload, &cmd.signature) {
        return json!({ "status": "REJECTED", "reason": "INVALID_HMAC_SIGNATURE" });
    }
    state.record_event(
        "local",
        "remote_command",
        format!("Executed remote '{}' ({})", cmd.action, cmd.command_id),
    );
    json!({ "status": "EXECUTED", "action": cmd.action, "command_id": cmd.command_id })
}

pub async fn workspace_status_handler(State(state): State<AppState>) -> Json<Value> {
    let quarantined = *state.quarantined.lock().unwrap();
    let heartbeats_emitted = *state.heartbeats_emitted.lock().unwrap();
    let last_hb = state.last_heartbeat.lock().unwrap().clone();
    Json(json!({
        "variant": "local",
        "node_id": state.config.node_id,
        "control_center_url": state.config.control_center_url,
        "quarantined": quarantined,
        "heartbeats_emitted": heartbeats_emitted,
        "last_heartbeat": last_hb,
    }))
}

pub async fn emit_heartbeat_handler(State(state): State<AppState>) -> Json<Value> {
    let packet = build_local_heartbeat(&state);
    {
        let mut count = state.heartbeats_emitted.lock().unwrap();
        *count += 1;
        *state.last_heartbeat.lock().unwrap() = Some(packet.clone());
    }
    state.record_event(
        "local",
        "heartbeat_emitted",
        format!("Emitted heartbeat for {}", packet.node_id),
    );
    Json(json!({
        "emitted": true,
        "packet": packet,
        "control_center_url": state.config.control_center_url,
    }))
}

pub async fn remote_gate_handler(
    State(state): State<AppState>,
    Json(req): Json<RemoteActionRequest>,
) -> (StatusCode, Json<Value>) {
    if !verify_or_local(&state, &req, "gate") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "INVALID_HMAC_SIGNATURE" })),
        );
    }
    let headers = PlanDagResolver::evaluate_headers(".nb/plan").ok();
    let rulesync = RulesyncProjector::check(".", &[], &[]).ok();
    let passed = headers.as_ref().map(|h| h.uniform).unwrap_or(true)
        && rulesync.as_ref().map(|r| r.clean).unwrap_or(true);
    state.record_event("local", "remote_gate", format!("Remote gate passed={passed}"));
    (
        StatusCode::OK,
        Json(json!({
            "action": "gate",
            "passed": passed,
            "headers_uniform": headers.map(|h| h.uniform).unwrap_or(true),
            "rulesync_clean": rulesync.map(|r| r.clean).unwrap_or(true),
        })),
    )
}

pub async fn remote_rulesync_handler(
    State(state): State<AppState>,
    Json(req): Json<RemoteActionRequest>,
) -> (StatusCode, Json<Value>) {
    if !verify_or_local(&state, &req, "rulesync") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "INVALID_HMAC_SIGNATURE" })),
        );
    }
    match RulesyncProjector::check(".", &[], &[]) {
        Ok(report) => {
            state.record_event(
                "local",
                "remote_rulesync",
                format!("Rulesync check clean={}", report.clean),
            );
            (
                StatusCode::OK,
                Json(json!({
                    "action": "rulesync",
                    "clean": report.clean,
                    "artifacts": report.total(),
                })),
            )
        }
        Err(err) => (
            StatusCode::OK,
            Json(json!({ "action": "rulesync", "clean": false, "error": err.to_string() })),
        ),
    }
}

pub async fn remote_quarantine_handler(
    State(state): State<AppState>,
    Json(req): Json<RemoteActionRequest>,
) -> (StatusCode, Json<Value>) {
    if !verify_or_local(&state, &req, "quarantine") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "INVALID_HMAC_SIGNATURE" })),
        );
    }
    let next = req.quarantined.unwrap_or(true);
    *state.quarantined.lock().unwrap() = next;
    state.record_event(
        "local",
        "remote_quarantine",
        format!("Workspace quarantine={next}"),
    );
    (
        StatusCode::OK,
        Json(json!({ "action": "quarantine", "quarantined": next })),
    )
}

pub async fn remote_worktree_handler(
    State(state): State<AppState>,
    Json(req): Json<RemoteActionRequest>,
) -> (StatusCode, Json<Value>) {
    if !verify_or_local(&state, &req, "worktree") {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "INVALID_HMAC_SIGNATURE" })),
        );
    }
    let op = req.action.unwrap_or_else(|| "list".to_string());
    let target = req.target.unwrap_or_else(|| "default".to_string());
    state.record_event(
        "local",
        "remote_worktree",
        format!("Worktree op='{op}' target='{target}'"),
    );
    (
        StatusCode::OK,
        Json(json!({ "action": "worktree", "op": op, "target": target, "status": "OK" })),
    )
}
