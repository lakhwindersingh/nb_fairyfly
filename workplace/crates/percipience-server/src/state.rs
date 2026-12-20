use chrono::{DateTime, Utc};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hmac::{Hmac, Mac};
use percipience_fleet::{FleetCoordinator, FleetNodeStatus, HeartbeatPacket};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PortalMode {
    All,
    Local,
    ControlCenter,
    Saas,
}

impl PortalMode {
    pub fn parse_str(s: &str) -> anyhow::Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "all" => Ok(Self::All),
            "local" => Ok(Self::Local),
            "control-center" | "control_center" | "cc" => Ok(Self::ControlCenter),
            "saas" => Ok(Self::Saas),
            other => anyhow::bail!(
                "Unknown portal mode '{other}'. Expected: local, control-center, saas, or all"
            ),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Local => "local",
            Self::ControlCenter => "control-center",
            Self::Saas => "saas",
        }
    }

    pub fn includes_local(&self) -> bool {
        cfg!(feature = "local") && matches!(self, Self::All | Self::Local)
    }

    pub fn includes_control_center(&self) -> bool {
        cfg!(feature = "control-center") && matches!(self, Self::All | Self::ControlCenter)
    }

    pub fn includes_saas(&self) -> bool {
        cfg!(feature = "saas") && matches!(self, Self::All | Self::Saas)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortalConfig {
    pub mode: PortalMode,
    pub node_id: String,
    pub control_center_url: Option<String>,
    pub license_file: Option<String>,
    pub heartbeat_interval_secs: u64,
    pub hmac_secret: String,
}

impl Default for PortalConfig {
    fn default() -> Self {
        let mode = if cfg!(feature = "control-center") || cfg!(feature = "saas") {
            PortalMode::All
        } else {
            PortalMode::Local
        };
        Self {
            mode,
            node_id: format!("node-{}", &Uuid::new_v4().to_string()[..8]),
            control_center_url: None,
            license_file: None,
            heartbeat_interval_secs: 30,
            hmac_secret: std::env::var("PERCIPIENCE_PORTAL_SECRET")
                .unwrap_or_else(|_| "percipience-portal-dev-secret-v3".to_string()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemoteCommand {
    pub command_id: String,
    pub target_node_id: String,
    pub action: String,
    pub args: Value,
    pub nonce: String,
    pub issued_at: DateTime<Utc>,
    pub signature: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceComplianceSnapshot {
    pub node_id: String,
    #[serde(default)]
    pub tenant_id: String,
    pub repo_name: String,
    pub plan_count: usize,
    pub headers_uniform: bool,
    pub rulesync_clean: bool,
    pub parity_score: f64,
    pub merkle_blocks: u64,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BillingCycle {
    Monthly,
    Yearly,
}

impl BillingCycle {
    pub fn parse_str(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "yearly" | "annual" | "annually" => Self::Yearly,
            _ => Self::Monthly,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Monthly => "monthly",
            Self::Yearly => "yearly",
        }
    }

    pub fn period_days(&self) -> i64 {
        match self {
            Self::Monthly => 30,
            Self::Yearly => 365,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SubscriptionStatus {
    Active,
    Canceled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TenantSubscription {
    pub subscription_id: String,
    pub tenant_id: String,
    pub tier: String,
    pub billing_cycle: BillingCycle,
    pub monthly_list_price_usd: f64,
    pub annual_discount_pct: u8,
    pub effective_monthly_usd: f64,
    pub billed_amount_usd: f64,
    pub status: SubscriptionStatus,
    pub current_period_start: DateTime<Utc>,
    pub current_period_end: DateTime<Utc>,
    pub license_id: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PaymentStatus {
    Pending,
    Paid,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaasUser {
    pub user_id: String,
    pub email: String,
    pub full_name: String,
    pub password_hash: String,
    pub tenant_scope: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PaymentReceipt {
    pub payment_id: String,
    pub tenant_id: String,
    pub payer_email: String,
    pub tier: String,
    pub billing_cycle: BillingCycle,
    pub amount_usd: f64,
    pub currency: String,
    pub provider: String,
    #[serde(default)]
    pub stripe_session_id: Option<String>,
    #[serde(default)]
    pub checkout_url: Option<String>,
    pub status: PaymentStatus,
    pub last4: Option<String>,
    pub created_at: DateTime<Utc>,
    pub paid_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SaasAccount {
    pub tenant_id: String,
    pub org_name: String,
    pub admin_email: String,
    pub tier: String,
    #[serde(default)]
    pub billing_cycle: Option<String>,
    #[serde(default)]
    pub subscription_id: Option<String>,
    #[serde(default)]
    pub payment_id: Option<String>,
    #[serde(default)]
    pub control_center_url: Option<String>,
    #[serde(default)]
    pub accepted_compliance_version: Option<String>,
    #[serde(default)]
    pub accepted_compliance_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub bootstrap_command: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MintedLicense {
    pub license_id: String,
    pub tenant_id: String,
    pub tier: String,
    pub max_seats: u32,
    #[serde(default)]
    pub control_center_url: Option<String>,
    pub issued_at: DateTime<Utc>,
    #[serde(default)]
    pub expires_at: Option<DateTime<Utc>>,
    pub revoked: bool,
    #[serde(default)]
    pub signing_alg: Option<String>,
    #[serde(default)]
    pub public_key: Option<String>,
    pub signature: String,
}

impl MintedLicense {
    pub fn canonical_signing_payload(&self) -> String {
        format!(
            "{}:{}:{}:{}:{}",
            self.license_id,
            self.tenant_id,
            self.tier,
            self.max_seats,
            self.control_center_url.as_deref().unwrap_or("")
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortalEvent {
    pub id: String,
    pub timestamp: DateTime<Utc>,
    pub variant: String,
    pub kind: String,
    pub message: String,
}

#[derive(Clone)]
pub struct AppState {
    pub config: PortalConfig,
    pub fleet: Arc<Mutex<FleetCoordinator>>,
    pub quarantined: Arc<Mutex<bool>>,
    pub heartbeats_emitted: Arc<Mutex<u64>>,
    pub last_heartbeat: Arc<Mutex<Option<HeartbeatPacket>>>,
    pub active_license: Arc<Mutex<Option<MintedLicense>>>,
    pub active_control_center_url: Arc<Mutex<Option<String>>>,
    pub pending_commands: Arc<Mutex<HashMap<String, Vec<RemoteCommand>>>>,
    pub compliance_snapshots: Arc<Mutex<HashMap<String, WorkspaceComplianceSnapshot>>>,
    pub node_plan_dags: Arc<Mutex<HashMap<String, serde_json::Value>>>,
    pub node_plan_headers: Arc<Mutex<HashMap<String, serde_json::Value>>>,
    pub node_token_summaries: Arc<Mutex<HashMap<String, serde_json::Value>>>,
    pub saas_users: Arc<Mutex<Vec<SaasUser>>>,
    pub saas_accounts: Arc<Mutex<Vec<SaasAccount>>>,
    pub saas_subscriptions: Arc<Mutex<Vec<TenantSubscription>>>,
    pub saas_payments: Arc<Mutex<Vec<PaymentReceipt>>>,
    pub minted_licenses: Arc<Mutex<Vec<MintedLicense>>>,
    pub imported_licenses: Arc<Mutex<Vec<MintedLicense>>>,
    pub events: Arc<Mutex<Vec<PortalEvent>>>,
    pub store: Option<crate::storage::TenantStore>,
}

impl AppState {
    pub fn new(config: PortalConfig) -> Self {
        let cc_url = config.control_center_url.clone();
        Self {
            config,
            fleet: Arc::new(Mutex::new(FleetCoordinator::new())),
            quarantined: Arc::new(Mutex::new(false)),
            heartbeats_emitted: Arc::new(Mutex::new(0)),
            last_heartbeat: Arc::new(Mutex::new(None)),
            active_license: Arc::new(Mutex::new(None)),
            active_control_center_url: Arc::new(Mutex::new(cc_url)),
            pending_commands: Arc::new(Mutex::new(HashMap::new())),
            compliance_snapshots: Arc::new(Mutex::new(HashMap::new())),
            node_plan_dags: Arc::new(Mutex::new(HashMap::new())),
            node_plan_headers: Arc::new(Mutex::new(HashMap::new())),
            node_token_summaries: Arc::new(Mutex::new(HashMap::new())),
            saas_users: Arc::new(Mutex::new(Vec::new())),
            saas_accounts: Arc::new(Mutex::new(Vec::new())),
            saas_subscriptions: Arc::new(Mutex::new(Vec::new())),
            saas_payments: Arc::new(Mutex::new(Vec::new())),
            minted_licenses: Arc::new(Mutex::new(Vec::new())),
            imported_licenses: Arc::new(Mutex::new(Vec::new())),
            events: Arc::new(Mutex::new(Vec::new())),
            store: crate::storage::TenantStore::from_env(),
        }
    }

    pub fn with_store(mut self, store: crate::storage::TenantStore) -> Self {
        self.store = Some(store);
        self
    }

    pub fn persist_tenant(&self, tenant_id: &str) {
        if let Some(ref store) = self.store {
            let _ = store.save_tenant(self, tenant_id);
        }
    }

    pub fn record_event(&self, variant: &str, kind: &str, message: impl Into<String>) {
        if let Ok(mut evs) = self.events.lock() {
            evs.push(PortalEvent {
                id: Uuid::new_v4().to_string(),
                timestamp: Utc::now(),
                variant: variant.to_string(),
                kind: kind.to_string(),
                message: message.into(),
            });
            if evs.len() > 100 {
                let drain_count = evs.len() - 100;
                evs.drain(0..drain_count);
            }
        }
    }

    pub fn sign_payload(&self, payload: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(self.config.hmac_secret.as_bytes())
            .expect("HMAC accepts any key length");
        mac.update(payload.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn verify_signature(&self, payload: &str, signature: &str) -> bool {
        self.sign_payload(payload) == signature
    }

    pub fn ed25519_signing_key(&self) -> SigningKey {
        if let Ok(hex_key) = std::env::var("PERCIPIENCE_ED25519_PRIVATE_KEY_HEX") {
            if let Ok(bytes) = hex::decode(hex_key.trim()) {
                if let Ok(arr) = <[u8; 32]>::try_from(bytes.as_slice()) {
                    return SigningKey::from_bytes(&arr);
                }
            }
        }
        let digest = Sha256::digest(self.config.hmac_secret.as_bytes());
        let seed: [u8; 32] = digest.into();
        SigningKey::from_bytes(&seed)
    }

    pub fn ed25519_verifying_key(&self) -> VerifyingKey {
        if let Ok(hex_key) = std::env::var("PERCIPIENCE_ED25519_PUBLIC_KEY_HEX") {
            if let Ok(bytes) = hex::decode(hex_key.trim()) {
                if let Ok(arr) = <[u8; 32]>::try_from(bytes.as_slice()) {
                    if let Ok(vk) = VerifyingKey::from_bytes(&arr) {
                        return vk;
                    }
                }
            }
        }
        self.ed25519_signing_key().verifying_key()
    }

    pub fn sign_license_ed25519(&self, lic: &MintedLicense) -> String {
        let sk = self.ed25519_signing_key();
        let sig = sk.sign(lic.canonical_signing_payload().as_bytes());
        hex::encode(sig.to_bytes())
    }

    pub fn verify_license(&self, lic: &MintedLicense) -> Result<(), &'static str> {
        if lic.revoked {
            return Err("LICENSE_REVOKED");
        }
        if let Some(exp) = lic.expires_at {
            if exp <= Utc::now() {
                return Err("LICENSE_EXPIRED");
            }
        }
        let payload = lic.canonical_signing_payload();
        if lic.signing_alg.as_deref() == Some("ed25519") || lic.signature.len() == 128 {
            let sig_bytes = hex::decode(lic.signature.trim())
                .map_err(|_| "INVALID_LICENSE_SIGNATURE")?;
            let sig_arr: [u8; 64] = sig_bytes
                .as_slice()
                .try_into()
                .map_err(|_| "INVALID_LICENSE_SIGNATURE")?;
            let sig = Signature::from_bytes(&sig_arr);
            let vk = self.ed25519_verifying_key();
            vk.verify(payload.as_bytes(), &sig)
                .map_err(|_| "INVALID_LICENSE_SIGNATURE")?;
            return Ok(());
        }

        if std::env::var("PERCIPIENCE_ED25519_STRICT").as_deref() == Ok("1") {
            return Err("ED25519_REQUIRED");
        }
        if !self.verify_signature(&payload, &lic.signature) {
            return Err("INVALID_LICENSE_SIGNATURE");
        }
        Ok(())
    }

    pub fn tenant_node_key(tenant_id: &str, node_id: &str) -> String {
        if tenant_id.is_empty() {
            node_id.to_string()
        } else {
            format!("{tenant_id}::{node_id}")
        }
    }

    pub fn fleet_node_statuses(&self) -> Vec<(String, FleetNodeStatus)> {
        self.fleet
            .lock()
            .map(|f| {
                let mut out = Vec::new();
                for status in [
                    FleetNodeStatus::Healthy,
                    FleetNodeStatus::Healing,
                    FleetNodeStatus::Offline,
                    FleetNodeStatus::Quarantined,
                ] {
                    for n in f.nodes_with_status(&status) {
                        out.push((n.node_id.clone(), n.status.clone()));
                    }
                }
                out
            })
            .unwrap_or_default()
    }
}
