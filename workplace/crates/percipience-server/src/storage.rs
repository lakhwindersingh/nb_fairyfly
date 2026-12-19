use crate::state::{
    AppState, MintedLicense, RemoteCommand, WorkspaceComplianceSnapshot,
};
use mysql_async::prelude::Queryable;
use percipience_fleet::FleetNode;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use tokio_postgres::NoTls;

const RLS_SCHEMA_SQL: &str =
    include_str!("../../../infra/sql/control_center_rls_schema.sql");
const MYSQL_SCHEMA_SQL: &str =
    include_str!("../../../infra/sql/control_center_mysql_schema.sql");

/// Multi-tenant persistent store for `(b) Enterprise Control Center`.
///
/// Backends:
/// 1. **MySQL / Cloud SQL** when `PERCIPIENCE_DATABASE_URL` or `DATABASE_URL` starts with `mysql`.
/// 2. **PostgreSQL / Cloud SQL with RLS** when `PERCIPIENCE_DATABASE_URL` or `DATABASE_URL` starts with `postgres`.
/// 3. **Tenant-partitioned file store** under `PERCIPIENCE_DATA_DIR`.
#[derive(Clone, Debug)]
pub enum TenantStore {
    File(PathBuf),
    Postgres { database_url: String },
    Mysql { database_url: String },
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
        if let Ok(db_url) = std::env::var("PERCIPIENCE_DATABASE_URL")
            .or_else(|_| std::env::var("DATABASE_URL"))
        {
            let trimmed = db_url.trim();
            if !trimmed.is_empty() && trimmed.starts_with("mysql") {
                return Some(Self::Mysql {
                    database_url: trimmed.to_string(),
                });
            }
            if !trimmed.is_empty() && trimmed.starts_with("postgres") {
                return Some(Self::Postgres {
                    database_url: trimmed.to_string(),
                });
            }
        }
        let dir = std::env::var("PERCIPIENCE_DATA_DIR").ok()?;
        let trimmed = dir.trim();
        if trimmed.is_empty() {
            return None;
        }
        Some(Self::new(PathBuf::from(trimmed)))
    }

    pub fn new(root: PathBuf) -> Self {
        Self::File(root)
    }

    pub fn postgres(database_url: String) -> Self {
        Self::Postgres { database_url }
    }

    pub fn mysql(database_url: String) -> Self {
        Self::Mysql { database_url }
    }

    pub fn root(&self) -> Option<&Path> {
        match self {
            Self::File(p) => Some(p.as_path()),
            Self::Postgres { .. } | Self::Mysql { .. } => None,
        }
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

    fn tenant_dir(root: &Path, tenant_id: &str) -> PathBuf {
        root.join("tenants").join(Self::sanitize_tenant(tenant_id))
    }

    fn build_snapshot(state: &AppState, tenant_id: &str) -> TenantSnapshot {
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

        TenantSnapshot {
            licenses,
            nodes,
            compliance,
            pending_commands,
        }
    }

    fn apply_snapshot(state: &AppState, snap: TenantSnapshot) {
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
                    merkle_commits: node.merkle_commits,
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
    }

    /// Persist a single tenant's licenses, fleet nodes, compliance snapshots, and queued commands.
    pub fn save_tenant(&self, state: &AppState, tenant_id: &str) -> anyhow::Result<()> {
        let snap = Self::build_snapshot(state, tenant_id);
        let json_str = serde_json::to_string_pretty(&snap)?;
        match self {
            Self::File(root) => {
                let dir = Self::tenant_dir(root, tenant_id);
                std::fs::create_dir_all(&dir)?;
                std::fs::write(dir.join("snapshot.json"), json_str.as_bytes())?;
            }
            Self::Postgres { database_url } => {
                let url = database_url.clone();
                let tid = Self::sanitize_tenant(tenant_id);
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn(async move {
                        let _ = Self::save_tenant_pg(&url, &tid, &json_str).await;
                    });
                }
            }
            Self::Mysql { database_url } => {
                let url = database_url.clone();
                let tid = Self::sanitize_tenant(tenant_id);
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn(async move {
                        let _ = Self::save_tenant_mysql(&url, &tid, &json_str).await;
                    });
                }
            }
        }
        Ok(())
    }

    async fn save_tenant_mysql(url: &str, tenant_id: &str, json_str: &str) -> anyhow::Result<()> {
        let pool = mysql_async::Pool::new(url);
        let mut conn = pool.get_conn().await?;
        conn.exec_drop(
            "INSERT INTO percipience_tenant_snapshots (tenant_id, snapshot_json)
             VALUES (?, ?)
             ON DUPLICATE KEY UPDATE snapshot_json = VALUES(snapshot_json), updated_at = CURRENT_TIMESTAMP",
            (tenant_id, json_str),
        )
        .await?;
        drop(conn);
        let _ = pool.disconnect().await;
        Ok(())
    }

    async fn save_tenant_pg(url: &str, tenant_id: &str, json_str: &str) -> anyhow::Result<()> {
        let (mut client, connection) = tokio_postgres::connect(url, NoTls).await?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        let tx = client.transaction().await?;
        tx.execute(
            "SELECT set_config('app.current_tenant_id', $1, true)",
            &[&tenant_id],
        )
        .await?;
        tx.execute(
            "INSERT INTO percipience_tenant_snapshots (tenant_id, snapshot_json, updated_at)
             VALUES ($1, $2, NOW())
             ON CONFLICT (tenant_id) DO UPDATE
               SET snapshot_json = EXCLUDED.snapshot_json, updated_at = NOW()",
            &[&tenant_id, &json_str],
        )
        .await?;
        tx.commit().await?;
        Ok(())
    }

    /// Hydrate all persisted tenant snapshots into `AppState` on Control Center startup.
    pub fn load_all(&self, state: &AppState) -> usize {
        match self {
            Self::File(root) => {
                let tenants_dir = root.join("tenants");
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
                    Self::apply_snapshot(state, snap);
                    loaded_tenants += 1;
                }
                loaded_tenants
            }
            Self::Postgres { database_url } => {
                let url = database_url.clone();
                let st = state.clone();
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn(async move {
                        let _ = Self::load_all_pg(&url, &st).await;
                    });
                }
                0
            }
            Self::Mysql { database_url } => {
                let url = database_url.clone();
                let st = state.clone();
                if let Ok(handle) = tokio::runtime::Handle::try_current() {
                    handle.spawn(async move {
                        let _ = Self::load_all_mysql(&url, &st).await;
                    });
                }
                0
            }
        }
    }

    async fn load_all_mysql(url: &str, state: &AppState) -> anyhow::Result<usize> {
        let pool = mysql_async::Pool::new(url);
        let mut conn = pool.get_conn().await?;
        conn.query_drop(MYSQL_SCHEMA_SQL).await?;
        let rows: Vec<String> = conn
            .query("SELECT snapshot_json FROM percipience_tenant_snapshots")
            .await?;
        drop(conn);
        let _ = pool.disconnect().await;
        let mut count = 0usize;
        for raw in rows {
            if let Ok(snap) = serde_json::from_str::<TenantSnapshot>(&raw) {
                Self::apply_snapshot(state, snap);
                count += 1;
            }
        }
        Ok(count)
    }

    async fn load_all_pg(url: &str, state: &AppState) -> anyhow::Result<usize> {
        let (mut client, connection) = tokio_postgres::connect(url, NoTls).await?;
        tokio::spawn(async move {
            let _ = connection.await;
        });
        client.batch_execute(RLS_SCHEMA_SQL).await?;
        let tx = client.transaction().await?;
        tx.execute("SELECT set_config('app.current_tenant_id', '*', true)", &[])
            .await?;
        let rows = tx
            .query("SELECT snapshot_json FROM percipience_tenant_snapshots", &[])
            .await?;
        tx.commit().await?;
        let mut count = 0usize;
        for row in rows {
            let raw: String = row.get(0);
            if let Ok(snap) = serde_json::from_str::<TenantSnapshot>(&raw) {
                Self::apply_snapshot(state, snap);
                count += 1;
            }
        }
        Ok(count)
    }
}
