use crate::state::{AppState, MintedLicense, SaasAccount};
use axum::{extract::State, http::StatusCode, Json};
use chrono::Utc;
use percipience_packager::CommercialTier;
use serde::Deserialize;
use serde_json::{json, Value};
use uuid::Uuid;

const CAPABILITIES_JSON: &str =
    include_str!("../../../portal/content/capabilities.json");
const COMPARATIVES_JSON: &str =
    include_str!("../../../portal/content/comparative_matrix.json");
const MULTI_AGENTIC_REPORT_MD: &str =
    include_str!("../../../docs/reports/multi_agentic_code_generation_comparison.md");

#[derive(Deserialize)]
pub struct CreateAccountRequest {
    pub org_name: String,
    pub admin_email: String,
    #[serde(default = "default_tier")]
    pub tier: String,
    pub control_center_url: Option<String>,
    #[serde(default)]
    pub accepted_compliance_version: Option<String>,
}

fn default_tier() -> String {
    "team".to_string()
}

#[derive(Deserialize)]
pub struct MintLicenseRequest {
    pub tenant_id: String,
    #[serde(default = "default_tier")]
    pub tier: String,
    pub control_center_url: Option<String>,
}

#[derive(Deserialize)]
pub struct RevokeLicenseRequest {
    pub license_id: String,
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

pub async fn list_accounts_handler(State(state): State<AppState>) -> Json<Value> {
    let accounts = state.saas_accounts.lock().unwrap().clone();
    Json(json!({ "accounts": accounts }))
}

pub async fn create_account_handler(
    State(state): State<AppState>,
    Json(req): Json<CreateAccountRequest>,
) -> (StatusCode, Json<Value>) {
    let slug: String = req
        .org_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let tenant_id = format!("tenant_{}", slug.trim_matches('_'));
    let cc_url = req
        .control_center_url
        .unwrap_or_else(|| "http://127.0.0.1:3100".to_string());
    let bootstrap_command = format!(
        "percipience commercial provision --tenant {} --tier {} && percipience server --mode local --control-center-url {}",
        tenant_id, req.tier, cc_url
    );
    let accepted_at = req
        .accepted_compliance_version
        .as_ref()
        .map(|_| Utc::now());
    let account = SaasAccount {
        tenant_id: tenant_id.clone(),
        org_name: req.org_name,
        admin_email: req.admin_email,
        tier: req.tier,
        control_center_url: Some(cc_url),
        accepted_compliance_version: req.accepted_compliance_version,
        accepted_compliance_at: accepted_at,
        created_at: Utc::now(),
        bootstrap_command,
    };
    state.saas_accounts.lock().unwrap().push(account.clone());
    state.record_event(
        "saas",
        "account_created",
        format!("Created enterprise account '{}'", tenant_id),
    );
    (StatusCode::CREATED, Json(json!({ "account": account })))
}

pub async fn list_licenses_handler(State(state): State<AppState>) -> Json<Value> {
    let licenses = state.minted_licenses.lock().unwrap().clone();
    Json(json!({ "licenses": licenses }))
}

pub async fn mint_license_handler(
    State(state): State<AppState>,
    Json(req): Json<MintLicenseRequest>,
) -> (StatusCode, Json<Value>) {
    let tier = CommercialTier::parse_str(&req.tier);
    let caps = tier.get_capabilities();
    let license_id = format!("nblic_{}", &Uuid::new_v4().to_string()[..12]);
    let account_cc_url = state
        .saas_accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.tenant_id == req.tenant_id)
        .and_then(|a| a.control_center_url.clone());
    let cc_url = req
        .control_center_url
        .or(account_cc_url)
        .or_else(|| Some("http://127.0.0.1:3100".to_string()));
    let mut lic = MintedLicense {
        license_id: license_id.clone(),
        tenant_id: req.tenant_id,
        tier: format!("plan_{}", tier.as_str()),
        max_seats: caps.max_seats,
        control_center_url: cc_url,
        issued_at: Utc::now(),
        expires_at: Some(Utc::now() + chrono::Duration::days(365)),
        revoked: false,
        signing_alg: Some("ed25519".to_string()),
        public_key: Some(hex::encode(state.ed25519_verifying_key().to_bytes())),
        signature: String::new(),
    };
    lic.signature = state.sign_license_ed25519(&lic);
    state.minted_licenses.lock().unwrap().push(lic.clone());
    state.record_event(
        "saas",
        "license_minted",
        format!("Minted license '{}' ({})", lic.license_id, lic.tier),
    );
    (StatusCode::CREATED, Json(json!({ "license": lic })))
}

pub async fn public_key_handler(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "algorithm": "ed25519",
        "public_key_hex": hex::encode(state.ed25519_verifying_key().to_bytes()),
    }))
}

pub async fn revoke_license_handler(
    State(state): State<AppState>,
    Json(req): Json<RevokeLicenseRequest>,
) -> Json<Value> {
    let mut found = false;
    {
        let mut lics = state.minted_licenses.lock().unwrap();
        for lic in lics.iter_mut() {
            if lic.license_id == req.license_id {
                lic.revoked = true;
                found = true;
            }
        }
    }
    if found {
        state.record_event(
            "saas",
            "license_revoked",
            format!("Revoked license '{}'", req.license_id),
        );
    }
    Json(json!({ "revoked": found, "license_id": req.license_id }))
}
