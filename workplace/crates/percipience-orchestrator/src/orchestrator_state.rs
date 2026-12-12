//! Authenticated, target-scoped orchestrator state for deterministic resumption.
//!
//! Implements §6 of `master_sequential_plan_orchestrator`. State is serialized
//! to JSON, signed with HMAC-SHA256, and replaced atomically. A resume run
//! verifies the signature before trusting any completed step, so a tampered or
//! truncated snapshot is rejected outright and the run fails closed.
//!
//! The signing key is never persisted here: it is supplied by the caller or
//! read from `BEEHIVE_ORCHESTRATOR_STATE_KEY` and must be at least 32 bytes.

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

type HmacSha256 = Hmac<Sha256>;

/// Minimum signing-key length, matching the README contract.
pub const MIN_STATE_KEY_BYTES: usize = 32;
/// Environment variable holding the private signing key.
pub const STATE_KEY_ENV: &str = "BEEHIVE_ORCHESTRATOR_STATE_KEY";
/// Error returned when a snapshot fails authentication.
pub const ERR_STATE_SIGNATURE_MISMATCH: &str = "ORCHESTRATOR_STATE_SIGNATURE_MISMATCH";
/// Error returned when the signing key is missing or too short.
pub const ERR_STATE_KEY_INVALID: &str = "ORCHESTRATOR_STATE_KEY_INVALID";

/// Lifecycle status of a sequential run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExecutionStatus {
    Initialized,
    Running,
    SuspendedTokenBudget,
    SuspendedManual,
    Completed,
    Quarantined,
}

/// Fine-grained progress of an in-flight step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SubPhase {
    Spawned,
    AstSynthesized,
    TestRunning,
    TddHealing,
}

/// One step that completed and sealed a recovery point.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompletedStep {
    pub step_id: String,
    pub plan_id: String,
    pub recovery_point: String,
    pub merkle_block_hash: String,
    pub tokens_consumed: u64,
    pub timestamp: DateTime<Utc>,
}

/// The step currently being executed when a run suspends.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InFlightStep {
    pub step_id: String,
    pub plan_id: String,
    pub sub_phase: SubPhase,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worktree_branch: Option<String>,
    pub retry_count: u32,
    pub tokens_spent_so_far: u64,
}

/// Token accounting snapshot persisted with the run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TokenAccounting {
    pub total_budget: u64,
    pub total_consumed: u64,
    pub tokens_remaining: u64,
    #[serde(default)]
    pub per_plan_usage: BTreeMap<String, u64>,
}

/// The complete resumable state snapshot.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrchestratorState {
    pub session_id: String,
    pub request_id: String,
    pub target_plan_id: String,
    pub execution_status: ExecutionStatus,
    #[serde(default)]
    pub completed_steps: Vec<CompletedStep>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub in_flight_step: Option<InFlightStep>,
    #[serde(default)]
    pub pending_steps: Vec<String>,
    pub token_accounting: TokenAccounting,
    pub last_checkpoint_timestamp: DateTime<Utc>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hmac_state_signature: Option<String>,
}

impl OrchestratorState {
    /// Canonical bytes covered by the signature.
    fn canonical_bytes(&self) -> Result<Vec<u8>> {
        let mut unsigned = self.clone();
        unsigned.hmac_state_signature = None;
        serde_json::to_vec(&unsigned).context("serialize orchestrator state")
    }

    /// Sign the state in place with `key`.
    pub fn sign(&mut self, key: &[u8]) -> Result<()> {
        let mut mac = HmacSha256::new_from_slice(key)
            .map_err(|_| anyhow::anyhow!("{ERR_STATE_KEY_INVALID}: invalid HMAC key"))?;
        mac.update(&self.canonical_bytes()?);
        let signature = hex::encode(mac.finalize().into_bytes());
        self.hmac_state_signature = Some(signature);
        Ok(())
    }

    /// Verify the embedded signature against `key`.
    pub fn verify(&self, key: &[u8]) -> Result<()> {
        let signature = self
            .hmac_state_signature
            .as_deref()
            .context(format!("{ERR_STATE_SIGNATURE_MISMATCH}: signature missing"))?;
        let mut mac = HmacSha256::new_from_slice(key)
            .map_err(|_| anyhow::anyhow!("{ERR_STATE_KEY_INVALID}: invalid HMAC key"))?;
        mac.update(&self.canonical_bytes()?);
        let expected = hex::encode(mac.finalize().into_bytes());
        if !constant_time_eq(signature.as_bytes(), expected.as_bytes()) {
            bail!("{ERR_STATE_SIGNATURE_MISMATCH}: orchestrator state is tampered or corrupted");
        }
        Ok(())
    }
}

/// Constant-time byte comparison so signature checks do not leak timing.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

/// Reads and writes authenticated state snapshots.
#[derive(Debug, Clone)]
pub struct OrchestratorStateManager {
    state_file: PathBuf,
    secret_key: Vec<u8>,
}

impl OrchestratorStateManager {
    /// Construct with an explicit key. Rejects keys shorter than 32 bytes.
    pub fn with_key<P: Into<PathBuf>>(state_file: P, secret_key: Vec<u8>) -> Result<Self> {
        if secret_key.len() < MIN_STATE_KEY_BYTES {
            bail!(
                "{ERR_STATE_KEY_INVALID}: a private signing key of at least {MIN_STATE_KEY_BYTES} bytes is required"
            );
        }
        Ok(Self {
            state_file: state_file.into(),
            secret_key,
        })
    }

    /// Construct from an explicit key, falling back to the environment.
    pub fn new<P: Into<PathBuf>>(state_file: P) -> Result<Self> {
        let key = match std::env::var(STATE_KEY_ENV) {
            Ok(value) if !value.trim().is_empty() => value.into_bytes(),
            _ => bail!(
                "{ERR_STATE_KEY_INVALID}: set {STATE_KEY_ENV} to a private key of at least {MIN_STATE_KEY_BYTES} bytes"
            ),
        };
        Self::with_key(state_file, key)
    }

    /// Target-isolated snapshot path under the workspace ledger directory.
    pub fn target_state_path(workspace_root: &Path, target_plan_id: &str) -> PathBuf {
        let digest = hex::encode(sha2::Sha256::digest(target_plan_id.as_bytes()));
        workspace_root
            .join(".nb/context/ledger")
            .join(format!("orchestrator_state_{}.json", &digest[..20]))
    }

    pub fn state_file(&self) -> &Path {
        &self.state_file
    }

    /// Sign and atomically persist the snapshot.
    pub fn save_state(&self, state: &mut OrchestratorState) -> Result<()> {
        state.hmac_state_signature = None;
        state.sign(&self.secret_key)?;
        if let Some(parent) = self.state_file.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("create state directory {}", parent.display()))?;
        }
        let serialized = serde_json::to_vec_pretty(state).context("serialize state for write")?;
        atomic_write(&self.state_file, &serialized)
    }

    /// Load and authenticate a snapshot. Returns `None` when no snapshot exists.
    pub fn load_and_verify_state(&self) -> Result<Option<OrchestratorState>> {
        if !self.state_file.exists() {
            return Ok(None);
        }
        let raw = fs::read(&self.state_file)
            .with_context(|| format!("read state {}", self.state_file.display()))?;
        let state: OrchestratorState = serde_json::from_slice(&raw)
            .with_context(|| format!("parse state {}", self.state_file.display()))?;
        state.verify(&self.secret_key)?;
        Ok(Some(state))
    }

    /// Filter `full_steps` down to the steps that are not yet complete.
    ///
    /// Returns the remaining steps plus the verified map of completed
    /// `step_id -> recovery_point`. Completed steps are fast-forwarded without
    /// re-computation.
    pub fn get_resume_queue<S>(
        &self,
        full_steps: &[S],
        step_id: impl Fn(&S) -> &str,
    ) -> Result<(Vec<usize>, BTreeMap<String, String>)> {
        let state = match self.load_and_verify_state()? {
            Some(state) => state,
            None => return Ok(((0..full_steps.len()).collect(), BTreeMap::new())),
        };

        let completed: BTreeMap<String, String> = state
            .completed_steps
            .iter()
            .map(|step| (step.step_id.clone(), step.recovery_point.clone()))
            .collect();

        let remaining = full_steps
            .iter()
            .enumerate()
            .filter(|(_, step)| !completed.contains_key(step_id(step)))
            .map(|(index, _)| index)
            .collect();

        Ok((remaining, completed))
    }
}

/// Write `bytes` to `path` via a sibling temp file and an atomic rename.
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension(format!(
        "{}.tmp",
        path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("json")
    ));
    fs::write(&tmp, bytes).with_context(|| format!("write temp state {}", tmp.display()))?;
    if let Ok(file) = fs::File::open(&tmp) {
        let _ = file.sync_all();
    }
    fs::rename(&tmp, path)
        .with_context(|| format!("commit state {}", path.display()))?;
    if let Some(parent) = path.parent() {
        if let Ok(dir) = fs::File::open(parent) {
            let _ = dir.sync_all();
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key() -> Vec<u8> {
        b"this-is-a-private-test-key-of-32b".to_vec()
    }

    fn state() -> OrchestratorState {
        OrchestratorState {
            session_id: "sess-1".into(),
            request_id: "REQ-1".into(),
            target_plan_id: "target".into(),
            execution_status: ExecutionStatus::Running,
            completed_steps: vec![CompletedStep {
                step_id: "step-root".into(),
                plan_id: "root".into(),
                recovery_point: "RP_root".into(),
                merkle_block_hash: "abc".into(),
                tokens_consumed: 1000,
                timestamp: Utc::now(),
            }],
            in_flight_step: None,
            pending_steps: vec!["target".into()],
            token_accounting: TokenAccounting {
                total_budget: 500_000,
                total_consumed: 1000,
                tokens_remaining: 499_000,
                per_plan_usage: BTreeMap::new(),
            },
            last_checkpoint_timestamp: Utc::now(),
            hmac_state_signature: None,
        }
    }

    #[test]
    fn short_key_is_rejected() {
        let err = OrchestratorStateManager::with_key("/tmp/x.json", b"short".to_vec())
            .unwrap_err()
            .to_string();
        assert!(err.contains(ERR_STATE_KEY_INVALID));
    }

    #[test]
    fn round_trip_signature_verifies() {
        let mut snapshot = state();
        snapshot.sign(&key()).unwrap();
        snapshot.verify(&key()).unwrap();
    }

    #[test]
    fn tampering_is_rejected() {
        let mut snapshot = state();
        snapshot.sign(&key()).unwrap();
        snapshot.pending_steps.push("injected".into());
        let err = snapshot.verify(&key()).unwrap_err().to_string();
        assert!(err.contains(ERR_STATE_SIGNATURE_MISMATCH));
    }

    #[test]
    fn wrong_key_is_rejected() {
        let mut snapshot = state();
        snapshot.sign(&key()).unwrap();
        let err = snapshot
            .verify(b"a-different-private-key-of-32-by").unwrap_err()
            .to_string();
        assert!(err.contains(ERR_STATE_SIGNATURE_MISMATCH));
    }

    #[test]
    fn save_and_load_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let manager = OrchestratorStateManager::with_key(&path, key()).unwrap();
        let mut snapshot = state();
        manager.save_state(&mut snapshot).unwrap();

        let loaded = manager.load_and_verify_state().unwrap().unwrap();
        assert_eq!(loaded.target_plan_id, "target");
        assert_eq!(loaded.completed_steps.len(), 1);
    }

    #[test]
    fn resume_queue_skips_completed_steps() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        let manager = OrchestratorStateManager::with_key(&path, key()).unwrap();
        let mut snapshot = state();
        manager.save_state(&mut snapshot).unwrap();

        let steps = vec!["step-root", "step-mid", "step-target"];
        let (remaining, completed) = manager
            .get_resume_queue(&steps, |step| *step)
            .unwrap();
        assert_eq!(remaining, vec![1, 2]);
        assert_eq!(completed.get("step-root").unwrap(), "RP_root");
    }

    #[test]
    fn target_paths_are_isolated() {
        let root = Path::new("/repo");
        let a = OrchestratorStateManager::target_state_path(root, "plan_a");
        let b = OrchestratorStateManager::target_state_path(root, "plan_b");
        assert_ne!(a, b);
        assert!(a.to_string_lossy().contains("orchestrator_state_"));
    }
}
