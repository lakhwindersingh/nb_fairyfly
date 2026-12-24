use crate::auth::{self, JwtClaims};
use crate::state::{
    AppState, BillingCycle, MintedLicense, PaymentReceipt, PaymentStatus, SaasAccount, SaasUser,
    SubscriptionStatus, TenantSubscription,
};
use sha2::{Digest, Sha256};
use axum::{
    extract::{Query, State},
    http::{HeaderMap, StatusCode},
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
    #[serde(default)]
    pub payment_id: Option<String>,
}

#[derive(Deserialize)]
pub struct CheckoutPaymentRequest {
    #[serde(default)]
    pub tenant_id: String,
    pub payer_email: String,
    #[serde(default = "default_tier")]
    pub tier: String,
    #[serde(default = "default_billing_cycle")]
    pub billing_cycle: String,
    #[serde(default)]
    pub account_type: Option<String>,
}

#[derive(Deserialize)]
pub struct ConfirmPaymentRequest {
    pub payment_id: String,
    #[serde(default)]
    pub payment_method_token: String,
    #[serde(default)]
    pub card_last4: Option<String>,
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

fn compute_subscription_pricing_for_mode(
    tier: &CommercialTier,
    cycle: BillingCycle,
    account_type: Option<&str>,
) -> (f64, u8, f64, f64) {
    let is_individual = account_type
        .map(|s| s.eq_ignore_ascii_case("individual"))
        .unwrap_or(false);
    if is_individual {
        let ind_monthly = match tier {
            CommercialTier::Free => 0.0,
            CommercialTier::Team => 49.0,
            CommercialTier::Business => 149.0,
            CommercialTier::Enterprise => tier_monthly_list_price(tier),
        };
        return match cycle {
            BillingCycle::Monthly => (ind_monthly, 0, ind_monthly, ind_monthly),
            BillingCycle::Yearly => {
                let eff = (ind_monthly * 0.80 * 100.0).round() / 100.0;
                let billed = (eff * 12.0 * 100.0).round() / 100.0;
                (ind_monthly, 20, eff, billed)
            }
        };
    }
    compute_subscription_pricing(tier, cycle)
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
    #[serde(default)]
    pub payment_id: Option<String>,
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

#[derive(Deserialize)]
pub struct RegisterUserRequest {
    pub email: String,
    #[serde(default)]
    pub full_name: String,
    pub password: String,
    #[serde(default = "default_tenant_scope")]
    pub tenant_scope: String,
}

fn default_tenant_scope() -> String {
    "*".to_string()
}

#[derive(Deserialize)]
pub struct LoginUserRequest {
    pub email: String,
    pub password: String,
}

fn hash_password(email: &str, password: &str) -> String {
    let mut h = Sha256::new();
    h.update(email.trim().to_ascii_lowercase().as_bytes());
    h.update(b":percipience-saas:");
    h.update(password.as_bytes());
    hex::encode(h.finalize())
}

pub async fn register_user_handler(
    State(state): State<AppState>,
    Json(req): Json<RegisterUserRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let email = req.email.trim().to_ascii_lowercase();
    if email.is_empty() || req.password.len() < 4 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "INVALID_REGISTRATION_INPUT", "detail": "Valid email and password (>= 4 chars) required." })),
        ));
    }
    let mut users = state.saas_users.lock().unwrap();
    if users.iter().any(|u| u.email == email) {
        return Err((
            StatusCode::CONFLICT,
            Json(json!({ "error": "USER_ALREADY_EXISTS" })),
        ));
    }
    let role = if req.tenant_scope == "*" {
        "platform_admin".to_string()
    } else {
        "tenant_admin".to_string()
    };
    let user = SaasUser {
        user_id: format!("usr_{}", &Uuid::new_v4().to_string()[..12]),
        email: email.clone(),
        full_name: if req.full_name.trim().is_empty() {
            email.clone()
        } else {
            req.full_name.trim().to_string()
        },
        password_hash: hash_password(&email, &req.password),
        tenant_scope: req.tenant_scope.clone(),
        role: role.clone(),
        created_at: Utc::now(),
    };
    users.push(user.clone());
    drop(users);

    let now = Utc::now().timestamp();
    let claims = JwtClaims {
        sub: email.clone(),
        tenant_id: req.tenant_scope,
        role,
        iss: "percipience-saas".to_string(),
        iat: now,
        exp: now + 86400,
    };
    let access_token = auth::sign_jwt(&state, &claims);
    state.record_event("saas", "user_registered", format!("Registered SaaS user '{}'", email));
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "token_type": "Bearer",
            "access_token": access_token,
            "user": { "user_id": user.user_id, "email": user.email, "full_name": user.full_name, "role": user.role }
        })),
    ))
}

pub async fn login_user_handler(
    State(state): State<AppState>,
    Json(req): Json<LoginUserRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let email = req.email.trim().to_ascii_lowercase();
    let expected_hash = hash_password(&email, &req.password);
    let user = state
        .saas_users
        .lock()
        .unwrap()
        .iter()
        .find(|u| u.email == email && u.password_hash == expected_hash)
        .cloned()
        .ok_or_else(|| {
            (
                StatusCode::UNAUTHORIZED,
                Json(json!({ "error": "INVALID_CREDENTIALS" })),
            )
        })?;
    let now = Utc::now().timestamp();
    let claims = JwtClaims {
        sub: user.email.clone(),
        tenant_id: user.tenant_scope.clone(),
        role: user.role.clone(),
        iss: "percipience-saas".to_string(),
        iat: now,
        exp: now + 86400,
    };
    let access_token = auth::sign_jwt(&state, &claims);
    Ok((
        StatusCode::OK,
        Json(json!({
            "token_type": "Bearer",
            "access_token": access_token,
            "user": { "user_id": user.user_id, "email": user.email, "full_name": user.full_name, "role": user.role }
        })),
    ))
}

pub async fn list_accounts_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let ctx = auth::require_authenticated_user(&state, &headers, None)?;
    let accounts: Vec<SaasAccount> = state
        .saas_accounts
        .lock()
        .unwrap()
        .iter()
        .filter(|a| {
            ctx.role == "platform_admin"
                || ctx.tenant_id.as_deref() == Some("*")
                || ctx.tenant_id.as_deref() == Some(&a.tenant_id)
        })
        .cloned()
        .collect();
    Ok(Json(json!({ "accounts": accounts })))
}

fn verify_paid_receipt(
    state: &AppState,
    payment_id: Option<&str>,
    expected_tier: &str,
    tenant_id: Option<&str>,
) -> Result<Option<String>, (StatusCode, Json<Value>)> {
    if expected_tier == "plan_free" {
        return Ok(payment_id.map(str::to_string));
    }
    let payments = state.saas_payments.lock().unwrap();
    if let Some(pid) = payment_id {
        if let Some(rec) = payments.iter().find(|p| p.payment_id == pid) {
            if rec.status == PaymentStatus::Paid && rec.tier == expected_tier {
                return Ok(Some(rec.payment_id.clone()));
            }
        }
    }
    if let Some(tid) = tenant_id {
        if let Some(rec) = payments
            .iter()
            .find(|p| p.tenant_id == tid && p.status == PaymentStatus::Paid && p.tier == expected_tier)
        {
            return Ok(Some(rec.payment_id.clone()));
        }
    }
    Err((
        StatusCode::PAYMENT_REQUIRED,
        Json(json!({
            "error": "PAYMENT_REQUIRED",
            "detail": format!("Verified payment required for '{}' before onboarding or minting license.", expected_tier)
        })),
    ))
}

pub async fn checkout_payment_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CheckoutPaymentRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, None)?;
    let tier = CommercialTier::parse_str(&req.tier);
    let cycle = BillingCycle::parse_str(&req.billing_cycle);
    let (_, _, _, amount_usd) = compute_subscription_pricing_for_mode(
        &tier,
        cycle,
        req.account_type.as_deref(),
    );
    let tier_id = format!("plan_{}", tier.as_str());
    let stripe_key = std::env::var("STRIPE_SECRET_KEY").ok().filter(|k| !k.trim().is_empty());
    let mut stripe_session_id = Some(format!("cs_test_{}", &Uuid::new_v4().to_string()[..12]));
    let mut checkout_url: Option<String> = None;
    let provider = if let Some(ref sk) = stripe_key {
        let client = reqwest::Client::new();
        let cents = (amount_usd * 100.0).round() as u64;
        if cents > 0 {
            let params = [
                ("mode", "payment".to_string()),
                ("customer_email", req.payer_email.clone()),
                ("line_items[0][price_data][currency]", "usd".to_string()),
                ("line_items[0][price_data][product_data][name]", format!("Percipience {} ({})", tier_id, cycle.as_str())),
                ("line_items[0][price_data][unit_amount]", cents.to_string()),
                ("line_items[0][quantity]", "1".to_string()),
                ("success_url", std::env::var("STRIPE_SUCCESS_URL").unwrap_or_else(|_| "https://percipience-saas-portal-873183573315.us-central1.run.app/onboarding?stripe=success".to_string())),
                ("cancel_url", std::env::var("STRIPE_CANCEL_URL").unwrap_or_else(|_| "https://percipience-saas-portal-873183573315.us-central1.run.app/onboarding?stripe=cancel".to_string())),
            ];
            if let Ok(resp) = client
                .post("https://api.stripe.com/v1/checkout/sessions")
                .bearer_auth(sk)
                .form(&params)
                .send()
                .await
            {
                if let Ok(v) = resp.json::<Value>().await {
                    if let Some(id) = v.get("id").and_then(|s| s.as_str()) {
                        stripe_session_id = Some(id.to_string());
                    }
                    checkout_url = v.get("url").and_then(|s| s.as_str()).map(str::to_string);
                }
            }
        }
        "stripe".to_string()
    } else {
        "stripe_sandbox".to_string()
    };
    let now = Utc::now();
    let is_free = amount_usd <= 0.0;
    let receipt = PaymentReceipt {
        payment_id: format!("pay_{}", &Uuid::new_v4().to_string()[..12]),
        tenant_id: req.tenant_id,
        payer_email: req.payer_email,
        tier: tier_id,
        billing_cycle: cycle,
        amount_usd,
        currency: "USD".to_string(),
        provider,
        stripe_session_id,
        checkout_url,
        status: if is_free {
            PaymentStatus::Paid
        } else {
            PaymentStatus::Pending
        },
        last4: None,
        created_at: now,
        paid_at: if is_free { Some(now) } else { None },
    };
    state.saas_payments.lock().unwrap().push(receipt.clone());
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "payment": receipt,
            "client_secret": format!("nbpay_sec_{}", receipt.payment_id),
        })),
    ))
}

pub async fn confirm_payment_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<ConfirmPaymentRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, None)?;
    if req.payment_method_token.trim().is_empty() && req.card_last4.as_deref().unwrap_or("").is_empty() {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": "PAYMENT_METHOD_REQUIRED" })),
        ));
    }
    let mut payments = state.saas_payments.lock().unwrap();
    let Some(rec) = payments.iter_mut().find(|p| p.payment_id == req.payment_id) else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(json!({ "error": "PAYMENT_NOT_FOUND" })),
        ));
    };
    rec.status = PaymentStatus::Paid;
    rec.paid_at = Some(Utc::now());
    rec.last4 = req.card_last4.or_else(|| Some("4242".to_string()));
    let confirmed = rec.clone();
    drop(payments);
    state.record_event(
        "saas",
        "payment_confirmed",
        format!("Confirmed payment '{}' (${:.2} {})", confirmed.payment_id, confirmed.amount_usd, confirmed.tier),
    );
    Ok((StatusCode::OK, Json(json!({ "payment": confirmed }))))
}

pub async fn list_payments_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, None)?;
    let payments = state.saas_payments.lock().unwrap().clone();
    Ok(Json(json!({ "payments": payments })))
}

pub async fn create_account_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CreateAccountRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let slug: String = req
        .org_name
        .to_ascii_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    let tenant_id = format!("tenant_{}", slug.trim_matches('_'));
    let _ctx = auth::require_authenticated_user(&state, &headers, Some(&tenant_id))?;

    let tier = CommercialTier::parse_str(&req.tier);
    let tier_id = format!("plan_{}", tier.as_str());
    let verified_payment_id =
        verify_paid_receipt(&state, req.payment_id.as_deref(), &tier_id, Some(&tenant_id))?;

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
        payment_id: verified_payment_id,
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
    Ok((
        StatusCode::CREATED,
        Json(json!({
            "account": account,
            "subscription": sub,
            "license": lic,
        })),
    ))
}

pub async fn list_subscriptions_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<SubscriptionQuery>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, query.tenant_id.as_deref())?;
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
    Ok(Json(json!({ "subscriptions": subs })))
}

pub async fn create_or_update_subscription_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<SubscribeRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, Some(&req.tenant_id))?;
    let tier = CommercialTier::parse_str(&req.tier);
    let tier_id = format!("plan_{}", tier.as_str());
    let _ = verify_paid_receipt(&state, None, &tier_id, Some(&req.tenant_id))?;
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
    Ok((
        StatusCode::OK,
        Json(json!({ "subscription": sub, "license": lic })),
    ))
}

pub async fn cancel_subscription_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<CancelSubscriptionRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, Some(&req.tenant_id))?;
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
    Ok(Json(json!({ "canceled": updated.is_some(), "subscription": updated })))
}

pub async fn list_licenses_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, None)?;
    let licenses = state.minted_licenses.lock().unwrap().clone();
    Ok(Json(json!({ "licenses": licenses })))
}

pub async fn mint_license_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<MintLicenseRequest>,
) -> Result<(StatusCode, Json<Value>), (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, Some(&req.tenant_id))?;
    let tier = CommercialTier::parse_str(&req.tier);
    let tier_id = format!("plan_{}", tier.as_str());
    let has_active_sub = state
        .saas_subscriptions
        .lock()
        .unwrap()
        .iter()
        .any(|s| s.tenant_id == req.tenant_id && s.status == SubscriptionStatus::Active && s.tier == tier_id);
    if !has_active_sub {
        let _ = verify_paid_receipt(&state, req.payment_id.as_deref(), &tier_id, Some(&req.tenant_id))?;
    }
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
        tier: tier_id,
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
    Ok((StatusCode::CREATED, Json(json!({ "license": lic }))))
}

pub async fn public_key_handler(State(state): State<AppState>) -> Json<Value> {
    Json(json!({
        "algorithm": "ed25519",
        "public_key_hex": hex::encode(state.ed25519_verifying_key().to_bytes()),
    }))
}

pub async fn revoke_license_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<RevokeLicenseRequest>,
) -> Result<Json<Value>, (StatusCode, Json<Value>)> {
    let _ctx = auth::require_authenticated_user(&state, &headers, None)?;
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
    Ok(Json(json!({ "revoked": found, "license_id": req.license_id })))
}

#[cfg(feature = "saas")]
const INTELLIJ_PLUGIN_ZIP: &[u8] =
    include_bytes!("../../../portal/downloads/percipience-intellij-plugin-1.0.0.zip");
#[cfg(feature = "saas")]
const VSCODE_EXTENSION_VSIX: &[u8] =
    include_bytes!("../../../portal/downloads/percipience-vscode-extension-1.0.0.vsix");

#[cfg(feature = "saas")]
pub async fn download_intellij_plugin_handler() -> (
    StatusCode,
    [(axum::http::header::HeaderName, &'static str); 3],
    &'static [u8],
) {
    (
        StatusCode::OK,
        [
            (axum::http::header::CONTENT_TYPE, "application/zip"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"percipience-intellij-plugin-1.0.0.zip\"",
            ),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        INTELLIJ_PLUGIN_ZIP,
    )
}

#[cfg(feature = "saas")]
pub async fn download_vscode_extension_handler() -> (
    StatusCode,
    [(axum::http::header::HeaderName, &'static str); 3],
    &'static [u8],
) {
    (
        StatusCode::OK,
        [
            (axum::http::header::CONTENT_TYPE, "application/octet-stream"),
            (
                axum::http::header::CONTENT_DISPOSITION,
                "attachment; filename=\"percipience-vscode-extension-1.0.0.vsix\"",
            ),
            (axum::http::header::CACHE_CONTROL, "no-store"),
        ],
        VSCODE_EXTENSION_VSIX,
    )
}
