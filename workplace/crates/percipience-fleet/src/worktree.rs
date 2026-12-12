/// Ephemeral Git worktree lease manager — Rust port of `workplace/core/worktree_engine.py` (§5.1)
///
/// Manages time-bound worktree leases under `.nb/workspaces/wt_<agent_id>/` with:
/// - POSIX PID probing to detect dead agents
/// - TTL enforcement and auto-reclaim of expired leases
/// - JSON persistence for cross-process visibility
use anyhow::{bail, Result};
use chrono::{DateTime, Duration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const DEFAULT_TTL_SECONDS: i64 = 3600;
pub const MAX_TTL_SECONDS: i64 = 86400;

// ─── Lease status ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum LeaseStatus {
    Active,
    Expired,
    Released,
    PidDead,
}

// ─── Lease record ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorktreeLease {
    pub lease_id: String,
    pub agent_id: String,
    pub worktree_path: PathBuf,
    pub pid: Option<u32>,
    pub acquired_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
    pub status: LeaseStatus,
    pub base_branch: String,
}

impl WorktreeLease {
    pub fn new(
        agent_id: impl Into<String>,
        workspaces_dir: &Path,
        ttl_seconds: i64,
        pid: Option<u32>,
        base_branch: impl Into<String>,
    ) -> Self {
        let lease_id = uuid::Uuid::new_v4().to_string();
        let agent_id = agent_id.into();
        let worktree_path = workspaces_dir.join(format!("wt_{}", agent_id));
        let now = Utc::now();
        let ttl = ttl_seconds.min(MAX_TTL_SECONDS).max(1);
        Self {
            lease_id,
            agent_id,
            worktree_path,
            pid,
            acquired_at: now,
            expires_at: now + Duration::seconds(ttl),
            status: LeaseStatus::Active,
            base_branch: base_branch.into(),
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }

    /// Probe whether the owning OS process is still running.
    /// On non-Unix platforms this always returns true (conservative).
    pub fn is_pid_alive(&self) -> bool {
        match self.pid {
            None => true,
            Some(pid) => {
                #[cfg(unix)]
                {
                    // kill(pid, 0) returns ESRCH if the process does not exist.
                    let result = libc_kill(pid, 0);
                    result == 0
                }
                #[cfg(not(unix))]
                {
                    true
                }
            }
        }
    }

    pub fn effective_status(&self) -> LeaseStatus {
        if self.status != LeaseStatus::Active {
            return self.status.clone();
        }
        if self.is_expired() {
            return LeaseStatus::Expired;
        }
        if !self.is_pid_alive() {
            return LeaseStatus::PidDead;
        }
        LeaseStatus::Active
    }
}

#[cfg(unix)]
fn libc_kill(pid: u32, sig: i32) -> i32 {
    extern "C" {
        fn kill(pid: i32, sig: i32) -> i32;
    }
    unsafe { kill(pid as i32, sig) }
}

// ─── In-memory lease store ────────────────────────────────────────────────────

#[derive(Default, Serialize, Deserialize)]
pub struct WorktreeLeaseStore {
    pub leases: HashMap<String, WorktreeLease>,
}

impl WorktreeLeaseStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, lease: WorktreeLease) {
        self.leases.insert(lease.lease_id.clone(), lease);
    }

    pub fn get(&self, lease_id: &str) -> Option<&WorktreeLease> {
        self.leases.get(lease_id)
    }

    pub fn remove(&mut self, lease_id: &str) -> Option<WorktreeLease> {
        self.leases.remove(lease_id)
    }

    /// Returns all leases that are active (not expired and pid alive).
    pub fn active_leases(&self) -> Vec<&WorktreeLease> {
        self.leases
            .values()
            .filter(|l| l.effective_status() == LeaseStatus::Active)
            .collect()
    }

    /// Returns all stale leases (expired or pid-dead).
    pub fn stale_leases(&self) -> Vec<&WorktreeLease> {
        self.leases
            .values()
            .filter(|l| {
                matches!(
                    l.effective_status(),
                    LeaseStatus::Expired | LeaseStatus::PidDead
                )
            })
            .collect()
    }
}

// ─── Lease manager ────────────────────────────────────────────────────────────

pub struct WorktreeLeaseManager {
    workspaces_dir: PathBuf,
    store: WorktreeLeaseStore,
}

impl WorktreeLeaseManager {
    pub fn new(workspaces_dir: impl Into<PathBuf>) -> Self {
        Self {
            workspaces_dir: workspaces_dir.into(),
            store: WorktreeLeaseStore::new(),
        }
    }

    /// Acquire a new lease for `agent_id`. Returns the lease.
    pub fn acquire(
        &mut self,
        agent_id: &str,
        ttl_seconds: Option<i64>,
        pid: Option<u32>,
        base_branch: &str,
    ) -> Result<WorktreeLease> {
        let ttl = ttl_seconds.unwrap_or(DEFAULT_TTL_SECONDS);
        if ttl > MAX_TTL_SECONDS {
            bail!("Requested TTL {}s exceeds maximum {}s", ttl, MAX_TTL_SECONDS);
        }
        let lease = WorktreeLease::new(agent_id, &self.workspaces_dir, ttl, pid, base_branch);
        self.store.insert(lease.clone());
        Ok(lease)
    }

    /// Mark a lease as released. Does not delete the worktree directory itself.
    pub fn release(&mut self, lease_id: &str) -> Result<WorktreeLease> {
        match self.store.leases.get_mut(lease_id) {
            Some(lease) => {
                lease.status = LeaseStatus::Released;
                Ok(lease.clone())
            }
            None => bail!("Lease '{}' not found", lease_id),
        }
    }

    /// Remove all expired and pid-dead leases from the store. Returns the count reclaimed.
    pub fn reclaim_stale(&mut self) -> usize {
        let stale_ids: Vec<String> = self
            .store
            .stale_leases()
            .iter()
            .map(|l| l.lease_id.clone())
            .collect();
        let count = stale_ids.len();
        for id in stale_ids {
            self.store.remove(&id);
        }
        count
    }

    pub fn active_count(&self) -> usize {
        self.store.active_leases().len()
    }

    pub fn store(&self) -> &WorktreeLeaseStore {
        &self.store
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn acquire_returns_active_lease() {
        let td = tempdir().unwrap();
        let mut mgr = WorktreeLeaseManager::new(td.path());
        let lease = mgr.acquire("agent_tester", None, None, "main").unwrap();
        assert_eq!(lease.status, LeaseStatus::Active);
        assert_eq!(lease.effective_status(), LeaseStatus::Active);
        assert!(lease.worktree_path.to_string_lossy().contains("wt_agent_tester"));
    }

    #[test]
    fn release_marks_lease_released() {
        let td = tempdir().unwrap();
        let mut mgr = WorktreeLeaseManager::new(td.path());
        let lease = mgr.acquire("agent_alpha", None, None, "main").unwrap();
        let released = mgr.release(&lease.lease_id).unwrap();
        assert_eq!(released.status, LeaseStatus::Released);
    }

    #[test]
    fn ttl_exceeding_max_is_rejected() {
        let td = tempdir().unwrap();
        let mut mgr = WorktreeLeaseManager::new(td.path());
        let err = mgr.acquire("agent_x", Some(MAX_TTL_SECONDS + 1), None, "main");
        assert!(err.is_err());
    }

    #[test]
    fn reclaim_stale_removes_expired_leases() {
        let td = tempdir().unwrap();
        let mut mgr = WorktreeLeaseManager::new(td.path());

        // Acquire a lease with 1-second TTL and manually backdate it
        let lease = mgr.acquire("agent_old", Some(1), None, "main").unwrap();

        // Backdate expires_at to simulate expiry
        if let Some(l) = mgr.store.leases.get_mut(&lease.lease_id) {
            l.expires_at = Utc::now() - Duration::seconds(10);
        }

        let reclaimed = mgr.reclaim_stale();
        assert_eq!(reclaimed, 1);
        assert_eq!(mgr.active_count(), 0);
    }

    #[test]
    fn default_ttl_is_one_hour() {
        let td = tempdir().unwrap();
        let mut mgr = WorktreeLeaseManager::new(td.path());
        let lease = mgr.acquire("agent_check", None, None, "main").unwrap();
        let age = (lease.expires_at - lease.acquired_at).num_seconds();
        assert_eq!(age, DEFAULT_TTL_SECONDS);
    }
}
