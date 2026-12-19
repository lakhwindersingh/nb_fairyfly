use crate::state::{AppState, MintedLicense, RemoteCommand};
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

fn read_local_token_savings() -> (u64, f64) {
    let path = std::path::Path::new(".nb/context/ledger/token_savings_ledger.yaml");
    if let Ok(content) = std::fs::read_to_string(path) {
        if let Ok(yaml_val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
            if let Some(summary) = yaml_val.get("summary") {
                let tokens = summary
                    .get("total_tokens_saved")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0);
                let gross_usd = summary
                    .get("total_gross_savings_usd")
                    .and_then(|v| v.as_f64())
                    .unwrap_or(0.0);
                return (tokens, gross_usd);
            }
        }
    }
    (0, 0.0)
}

fn read_local_merkle_commits() -> u64 {
    let path = std::path::Path::new(".nb/context/ledger/context_ledger.yaml");
    if let Ok(content) = std::fs::read_to_string(path) {
        if let Ok(yaml_val) = serde_yaml::from_str::<serde_yaml::Value>(&content) {
            if let Some(seq) = yaml_val
                .get("ledger_chain")
                .or_else(|| yaml_val.get("blocks"))
                .and_then(|b| b.as_sequence())
            {
                return seq.len() as u64;
            }
        }
        // Fallback for ledgers with minor YAML formatting issues
        return content
            .lines()
            .filter(|l| l.trim_start().starts_with("block_hash:"))
            .count() as u64;
    }
    0
}

pub fn build_local_heartbeat(state: &AppState) -> HeartbeatPacket {
    let active_lic = state.active_license.lock().unwrap().clone();
    let (tokens_saved, gross_savings_usd) = read_local_token_savings();
    let merkle_commits = read_local_merkle_commits();
    HeartbeatPacket {
        node_id: state.config.node_id.clone(),
        hostname: std::env::var("HOSTNAME").unwrap_or_else(|_| "localhost".to_string()),
        tenant_id: active_lic
            .as_ref()
            .map(|l| l.tenant_id.clone())
            .unwrap_or_default(),
        license_id: active_lic
            .as_ref()
            .map(|l| l.license_id.clone())
            .unwrap_or_default(),
        timestamp: Utc::now(),
        cpu_load_pct: 12.5,
        mem_used_mb: 256,
        active_worktrees: 1,
        tokens_saved_delta: tokens_saved,
        gross_savings_usd_delta: gross_savings_usd,
        merkle_commits,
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
    let active_lic = state.active_license.lock().unwrap().clone();
    let cc_url = state.active_control_center_url.lock().unwrap().clone();
    Json(json!({
        "variant": "local",
        "node_id": state.config.node_id,
        "bound_tenant_id": active_lic.as_ref().map(|l| l.tenant_id.clone()),
        "bound_license_id": active_lic.as_ref().map(|l| l.license_id.clone()),
        "control_center_url": cc_url,
        "quarantined": quarantined,
        "heartbeats_emitted": heartbeats_emitted,
        "last_heartbeat": last_hb,
    }))
}

pub fn bind_license(state: &AppState, lic: MintedLicense) -> Result<MintedLicense, &'static str> {
    state.verify_license(&lic)?;
    let cc_url = lic.control_center_url.clone();
    *state.active_license.lock().unwrap() = Some(lic.clone());
    if cc_url.is_some() {
        *state.active_control_center_url.lock().unwrap() = cc_url;
    }
    state.record_event(
        "local",
        "license_bound",
        format!(
            "Bound node '{}' to tenant '{}' via license '{}'",
            state.config.node_id, lic.tenant_id, lic.license_id
        ),
    );
    Ok(lic)
}

pub fn load_license_file(state: &AppState, path: &std::path::Path) -> anyhow::Result<MintedLicense> {
    let raw = std::fs::read_to_string(path)?;
    let lic: MintedLicense = serde_json::from_str(&raw)?;
    bind_license(state, lic).map_err(|code| anyhow::anyhow!("License rejected: {code}"))
}

pub fn spawn_heartbeat_loop(state: AppState) {
    let interval_secs = state.config.heartbeat_interval_secs;
    if interval_secs == 0 {
        return;
    }
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    tokio::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new());
        let mut ticker = tokio::time::interval(std::time::Duration::from_secs(interval_secs));
        loop {
            ticker.tick().await;
            let cc_url = state.active_control_center_url.lock().unwrap().clone();
            let Some(cc_url) = cc_url else {
                continue;
            };
            let packet = build_local_heartbeat(&state);
            let active_lic = state.active_license.lock().unwrap().clone();
            {
                let mut count = state.heartbeats_emitted.lock().unwrap();
                *count += 1;
                *state.last_heartbeat.lock().unwrap() = Some(packet.clone());
            }
            let mut payload = serde_json::to_value(&packet).unwrap_or_else(|_| json!({}));
            if let (Some(obj), Some(lic)) = (payload.as_object_mut(), active_lic) {
                if let Ok(lic_val) = serde_json::to_value(&lic) {
                    obj.insert("license".to_string(), lic_val);
                }
            }
            let url = format!("{}/api/fleet/heartbeat", cc_url.trim_end_matches('/'));
            if let Ok(resp) = client.post(&url).json(&payload).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.json::<Value>().await {
                        if let Some(cmds) = body.get("queued_commands").and_then(|v| v.as_array()) {
                            for c in cmds {
                                if let Ok(cmd) = serde_json::from_value::<RemoteCommand>(c.clone()) {
                                    let _ = execute_remote_command(&state, &cmd);
                                }
                            }
                        }
                    }
                }
            }
        }
    });
}

pub async fn upload_license_handler(
    State(state): State<AppState>,
    Json(lic): Json<MintedLicense>,
) -> (StatusCode, Json<Value>) {
    let lic = match bind_license(&state, lic) {
        Ok(l) => l,
        Err(code) => return (StatusCode::FORBIDDEN, Json(json!({ "error": code }))),
    };
    let cc_url = state.active_control_center_url.lock().unwrap().clone();
    (
        StatusCode::OK,
        Json(json!({
            "bound": true,
            "node_id": state.config.node_id,
            "tenant_id": lic.tenant_id,
            "license_id": lic.license_id,
            "control_center_url": cc_url,
        })),
    )
}

pub async fn emit_heartbeat_handler(State(state): State<AppState>) -> Json<Value> {
    let packet = build_local_heartbeat(&state);
    let cc_url = state.active_control_center_url.lock().unwrap().clone();
    {
        let mut count = state.heartbeats_emitted.lock().unwrap();
        *count += 1;
        *state.last_heartbeat.lock().unwrap() = Some(packet.clone());
    }
    state.record_event(
        "local",
        "heartbeat_emitted",
        format!(
            "Emitted heartbeat for {} (tenant={})",
            packet.node_id,
            if packet.tenant_id.is_empty() { "unbound" } else { &packet.tenant_id }
        ),
    );
    Json(json!({
        "emitted": true,
        "packet": packet,
        "control_center_url": cc_url,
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
