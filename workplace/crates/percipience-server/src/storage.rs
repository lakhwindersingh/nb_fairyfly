use crate::state::{
    AppState, MintedLicense, RemoteCommand, WorkspaceComplianceSnapshot,
};
use percipience_fleet::FleetNode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Physical per-tenant persistent store under `PERCIPIENCE_DATA_DIR`.
///
/// Layout:
/// ```text
/// <data_dir>/tenants/<sanitized_tenant_id>/
///   ├── licenses.json
///   ├── fleet_nodes.json
///   ├── compliance.json
///   └── pending_commands.json
/// ```
#[derive(Clone, Debug)]
pub struct TenantStore {
    root: PathBuf,
}

#[derive(Serialize, Deserialize, Default)]
struct TenantSnapshot {
    licenses: Vec<MintedLicense>,
    nodes: Vec<FleetNode>,
    compliance: Vec<WorkspaceComplianceSnapshot>,
    pending_commands: HashMap<String, Vec<RemoteCommand>>,
}

impl TenantStore {
    pub fn from_env() -> Option<Self> {
        let dir = std::env::var("PERCIPIENCE_DATA_DIR").ok()?;
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(Self::new(PathBuf::from(trimmed)))
    }

    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn sanitize_tenant(tenant_id: &str) -> String {
        let raw = if tenant_id.is_empty() { "default" } else { tenant_id };
        let cleaned: String = raw
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        if cleaned.is_empty() {
            "default".to_string()
        } else {
            cleaned
        }
    }

    fn tenant_dir(&self, tenant_id: &str) -> PathBuf {
        self.root.join("tenants").join(Self::sanitize_tenant(tenant_id))
    }

    /// Persist a single tenant's licenses, fleet nodes, compliance snapshots, and queued commands.
    pub fn save_tenant(&self, state: &AppState, tenant_id: &str) -> anyhow::Result<()> {
        let dir = self.tenant_dir(tenant_id);
        std::fs::create_dir_all(&dir)?;

        let licenses: Vec<MintedLicense> = state
            .imported_licenses
            .lock()
            .unwrap()
            .iter()
            .filter(|l| l.tenant_id == tenant_id)
            .cloned()
            .collect();

        let nodes: Vec<FleetNode> = state
            .fleet
            .lock()
            .unwrap()
            .nodes_for_tenant(tenant_id)
            .into_iter()
            .cloned()
            .collect();

        let compliance: Vec<WorkspaceComplianceSnapshot> = state
            .compliance_snapshots
            .lock()
            .unwrap()
            .values()
            .filter(|s| s.tenant_id == tenant_id)
            .cloned()
            .collect();

        let prefix = if tenant_id.is_empty() {
            String::new()
        } else {
            format!("{tenant_id}::")
        };
        let pending_commands: HashMap<String, Vec<RemoteCommand>> = state
            .pending_commands
            .lock()
            .unwrap()
            .iter()
            .filter(|(k, _)| {
                if prefix.is_empty() {
                    !k.contains("::")
                } else {
                    k.starts_with(&prefix)
                }
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();

        let snap = TenantSnapshot {
            licenses,
            nodes,
            compliance,
            pending_commands,
        };
        let bytes = serde_json::to_vec_pretty(&snap)?;
        std::fs::write(dir.join("snapshot.json"), bytes)?;
        Ok(())
    }

    /// Hydrate all persisted tenant directories into `AppState` on Control Center startup.
    pub fn load_all(&self, state: &AppState) -> usize {
        let tenants_dir = self.root.join("tenants");
        let Ok(entries) = std::fs::read_dir(&tenants_dir) else {
            return 0;
        };
        let mut loaded_tenants = 0usize;
        for entry in entries.flatten() {
            let snap_path = entry.path().join("snapshot.json");
            if !snap_path.is_file() {
                continue;
            }
            let Ok(raw) = std::fs::read_to_string(&snap_path) else {
                continue;
            };
            let Ok(snap) = serde_json::from_str::<TenantSnapshot>(&raw) else {
                continue;
            };

            {
                let mut lics = state.imported_licenses.lock().unwrap();
                for lic in snap.licenses {
                    if !lics.iter().any(|existing| existing.license_id == lic.license_id) {
                        lics.push(lic);
                    }
                }
            }
            {
                let mut fleet = state.fleet.lock().unwrap();
                for node in snap.nodes {
                    let pkt = percipience_fleet::HeartbeatPacket {
                        node_id: node.node_id,
                        hostname: node.hostname,
                        tenant_id: node.tenant_id,
                        license_id: node.license_id,
                        timestamp: node.last_seen,
                        cpu_load_pct: 0.0,
                        mem_used_mb: 0,
                        active_worktrees: node.active_worktrees,
                        tokens_saved_delta: node.total_tokens_saved,
                        gross_savings_usd_delta: node.total_gross_savings_usd,
                    };
                    let _ = fleet.ingest_heartbeat(pkt);
                }
            }
            {
                let mut comp = state.compliance_snapshots.lock().unwrap();
                for c in snap.compliance {
                    let key = AppState::tenant_node_key(&c.tenant_id, &c.node_id);
                    comp.insert(key, c);
                }
            }
            {
                let mut cmds = state.pending_commands.lock().unwrap();
                for (k, v) in snap.pending_commands {
                    cmds.insert(k, v);
                }
            }
            loaded_tenants += 1;
        }
        loaded_tenants
    }
}
