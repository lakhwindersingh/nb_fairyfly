use crate::state::{
    AppState, BillingCycle, MintedLicense, SaasAccount, SubscriptionStatus, TenantSubscription,
};
use axum::{
    extract::{Query, State},
    http::StatusCode,
    Json,
};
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
    #[serde(default = "default_billing_cycle")]
    pub billing_cycle: String,
    pub control_center_url: Option<String>,
    #[serde(default)]
    pub accepted_compliance_version: Option<String>,
}

fn default_tier() -> String {
    "team".to_string()
}

fn default_billing_cycle() -> String {
    "monthly".to_string()
}

#[derive(Deserialize)]
pub struct SubscribeRequest {
    pub tenant_id: String,
    #[serde(default = "default_tier")]
    pub tier: String,
    #[serde(default = "default_billing_cycle")]
    pub billing_cycle: String,
    pub control_center_url: Option<String>,
}

#[derive(Deserialize)]
pub struct CancelSubscriptionRequest {
    pub tenant_id: String,
}

#[derive(Deserialize, Default)]
pub struct SubscriptionQuery {
    pub tenant_id: Option<String>,
}

fn tier_monthly_list_price(tier: &CommercialTier) -> f64 {
    match tier {
        CommercialTier::Free => 0.0,
        CommercialTier::Team => 1499.0,
        CommercialTier::Business => 4499.0,
        CommercialTier::Enterprise => 9999.0,
    }
}

fn compute_subscription_pricing(tier: &CommercialTier, cycle: BillingCycle) -> (f64, u8, f64, f64) {
    let list_monthly = tier_monthly_list_price(tier);
    match cycle {
        BillingCycle::Monthly => (list_monthly, 0, list_monthly, list_monthly),
        BillingCycle::Yearly => {
            let discount_pct = 20;
            let eff_monthly = (list_monthly * 0.80 * 100.0).round() / 100.0;
            let billed = (eff_monthly * 12.0 * 100.0).round() / 100.0;
            (list_monthly, discount_pct, eff_monthly, billed)
        }
    }
}

fn mint_aligned_license(
    state: &AppState,
    tenant_id: &str,
    tier: &CommercialTier,
    cc_url: Option<String>,
    period_days: i64,
) -> MintedLicense {
    let caps = tier.get_capabilities();
    let license_id = format!("nblic_{}", &Uuid::new_v4().to_string()[..12]);
    let now = Utc::now();
    let mut lic = MintedLicense {
        license_id,
        tenant_id: tenant_id.to_string(),
        tier: format!("plan_{}", tier.as_str()),
        max_seats: caps.max_seats,
        control_center_url: cc_url,
        issued_at: now,
        expires_at: Some(now + chrono::Duration::days(period_days)),
        revoked: false,
        signing_alg: Some("ed25519".to_string()),
        public_key: Some(hex::encode(state.ed25519_verifying_key().to_bytes())),
        signature: String::new(),
    };
    lic.signature = state.sign_license_ed25519(&lic);
    state.minted_licenses.lock().unwrap().push(lic.clone());
    lic
}

fn upsert_subscription_internal(
    state: &AppState,
    tenant_id: &str,
    tier_str: &str,
    cycle_str: &str,
    cc_url_override: Option<String>,
) -> (TenantSubscription, MintedLicense) {
    let tier = CommercialTier::parse_str(tier_str);
    let cycle = BillingCycle::parse_str(cycle_str);
    let (list_monthly, discount_pct, eff_monthly, billed) =
        compute_subscription_pricing(&tier, cycle);
    let account_cc_url = state
        .saas_accounts
        .lock()
        .unwrap()
        .iter()
        .find(|a| a.tenant_id == tenant_id)
        .and_then(|a| a.control_center_url.clone());
    let cc_url = cc_url_override
        .or(account_cc_url)
        .or_else(|| Some("http://127.0.0.1:3100".to_string()));
    let lic = mint_aligned_license(state, tenant_id, &tier, cc_url, cycle.period_days());
    let now = Utc::now();
    let period_end = lic.expires_at.unwrap_or_else(|| now + chrono::Duration::days(cycle.period_days()));
    let tier_id = format!("plan_{}", tier.as_str());

    let mut subs = state.saas_subscriptions.lock().unwrap();
    if let Some(existing) = subs.iter_mut().find(|s| s.tenant_id == tenant_id) {
        existing.tier = tier_id.clone();
        existing.billing_cycle = cycle;
        existing.monthly_list_price_usd = list_monthly;
        existing.annual_discount_pct = discount_pct;
        existing.effective_monthly_usd = eff_monthly;
        existing.billed_amount_usd = billed;
        existing.status = SubscriptionStatus::Active;
        existing.current_period_start = now;
        existing.current_period_end = period_end;
        existing.license_id = lic.license_id.clone();
        existing.updated_at = now;
        return (existing.clone(), lic);
    }

    let sub = TenantSubscription {
        subscription_id: format!("sub_{}", &Uuid::new_v4().to_string()[..12]),
        tenant_id: tenant_id.to_string(),
        tier: tier_id,
        billing_cycle: cycle,
        monthly_list_price_usd: list_monthly,
        annual_discount_pct: discount_pct,
        effective_monthly_usd: eff_monthly,
        billed_amount_usd: billed,
        status: SubscriptionStatus::Active,
        current_period_start: now,
        current_period_end: period_end,
        license_id: lic.license_id.clone(),
        created_at: now,
        updated_at: now,
    };
    subs.push(sub.clone());
    (sub, lic)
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
    let cycle = BillingCycle::parse_str(&req.billing_cycle);
    let (sub, lic) =
        upsert_subscription_internal(&state, &tenant_id, &req.tier, cycle.as_str(), Some(cc_url.clone()));
    let bootstrap_command = format!(
        "percipience commercial provision --tenant {} --tier {} && percipience server --mode local --control-center-url {}",
        tenant_id, sub.tier, cc_url
    );
    let accepted_at = req
        .accepted_compliance_version
        .as_ref()
        .map(|_| Utc::now());
    let account = SaasAccount {
        tenant_id: tenant_id.clone(),
        org_name: req.org_name,
        admin_email: req.admin_email,
        tier: sub.tier.clone(),
        billing_cycle: Some(cycle.as_str().to_string()),
        subscription_id: Some(sub.subscription_id.clone()),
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
        format!(
            "Created enterprise account '{}' ({} / {})",
            tenant_id,
            sub.tier,
            cycle.as_str()
        ),
    );
    (
        StatusCode::CREATED,
        Json(json!({
            "account": account,
            "subscription": sub,
            "license": lic,
        })),
    )
}

pub async fn list_subscriptions_handler(
    State(state): State<AppState>,
    Query(query): Query<SubscriptionQuery>,
) -> Json<Value> {
    let subs: Vec<TenantSubscription> = state
        .saas_subscriptions
        .lock()
        .unwrap()
        .iter()
        .filter(|s| {
            query
                .tenant_id
                .as_ref()
                .map(|tid| &s.tenant_id == tid)
                .unwrap_or(true)
        })
        .cloned()
        .collect();
    Json(json!({ "subscriptions": subs }))
}

pub async fn create_or_update_subscription_handler(
    State(state): State<AppState>,
    Json(req): Json<SubscribeRequest>,
) -> (StatusCode, Json<Value>) {
    let (sub, lic) = upsert_subscription_internal(
        &state,
        &req.tenant_id,
        &req.tier,
        &req.billing_cycle,
        req.control_center_url,
    );
    {
        let mut accounts = state.saas_accounts.lock().unwrap();
        if let Some(acc) = accounts.iter_mut().find(|a| a.tenant_id == req.tenant_id) {
            acc.tier = sub.tier.clone();
            acc.billing_cycle = Some(sub.billing_cycle.as_str().to_string());
            acc.subscription_id = Some(sub.subscription_id.clone());
        }
    }
    state.record_event(
        "saas",
        "subscription_updated",
        format!(
            "Subscribed '{}' to {} ({})",
            req.tenant_id,
            sub.tier,
            sub.billing_cycle.as_str()
        ),
    );
    (
        StatusCode::OK,
        Json(json!({ "subscription": sub, "license": lic })),
    )
}

pub async fn cancel_subscription_handler(
    State(state): State<AppState>,
    Json(req): Json<CancelSubscriptionRequest>,
) -> Json<Value> {
    let mut updated: Option<TenantSubscription> = None;
    {
        let mut subs = state.saas_subscriptions.lock().unwrap();
        if let Some(sub) = subs.iter_mut().find(|s| s.tenant_id == req.tenant_id) {
            sub.status = SubscriptionStatus::Canceled;
            sub.updated_at = Utc::now();
            updated = Some(sub.clone());
        }
    }
    if updated.is_some() {
        state.record_event(
            "saas",
            "subscription_canceled",
            format!("Canceled subscription for '{}'", req.tenant_id),
        );
    }
    Json(json!({ "canceled": updated.is_some(), "subscription": updated }))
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
