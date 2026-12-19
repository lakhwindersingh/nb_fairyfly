/// Fleet coordinator — Rust port of `workplace/core/fleet_manager.py` (§5.1)
///
/// Manages a registry of distributed workstation/runner nodes,
/// evaluates liveness, aggregates FinOps metrics, and surfaces
/// the fleet health status used by the portal and swarm CLI.
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// ─── Node status ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FleetNodeStatus {
    Healthy,
    Healing,
    Offline,
    Quarantined,
}

impl FleetNodeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Healthy => "HEALTHY",
            Self::Healing => "HEALING",
            Self::Offline => "OFFLINE",
            Self::Quarantined => "QUARANTINED",
        }
    }
}

// ─── Heartbeat packet ─────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatPacket {
    pub node_id: String,
    pub hostname: String,
    #[serde(default)]
    pub tenant_id: String,
    #[serde(default)]
    pub license_id: String,
    pub timestamp: DateTime<Utc>,
    pub cpu_load_pct: f32,
    pub mem_used_mb: u64,
    pub active_worktrees: u32,
    /// Cumulative token savings reported by the node.
    pub tokens_saved_delta: u64,
    /// Cumulative gross savings USD reported by the node.
    pub gross_savings_usd_delta: f64,
    /// Total Merkle ledger commits recorded on the node.
    #[serde(default)]
    pub merkle_commits: u64,
}

// ─── Fleet node ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetNode {
    pub node_id: String,
    pub hostname: String,
    #[serde(default)]
    pub tenant_id: String,
    #[serde(default)]
    pub license_id: String,
    pub status: FleetNodeStatus,
    pub last_seen: DateTime<Utc>,
    pub total_tokens_saved: u64,
    pub total_gross_savings_usd: f64,
    #[serde(default)]
    pub merkle_commits: u64,
    pub active_worktrees: u32,
}

impl FleetNode {
    pub fn from_heartbeat(packet: &HeartbeatPacket) -> Self {
        Self {
            node_id: packet.node_id.clone(),
            hostname: packet.hostname.clone(),
            tenant_id: packet.tenant_id.clone(),
            license_id: packet.license_id.clone(),
            status: FleetNodeStatus::Healthy,
            last_seen: packet.timestamp,
            total_tokens_saved: packet.tokens_saved_delta,
            total_gross_savings_usd: packet.gross_savings_usd_delta,
            merkle_commits: packet.merkle_commits,
            active_worktrees: packet.active_worktrees,
        }
    }

    /// A node is considered offline if no heartbeat in the last 60 seconds.
    pub fn is_stale(&self) -> bool {
        (Utc::now() - self.last_seen).num_seconds() > 60
    }
}

// ─── Fleet FinOps report ──────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FleetReport {
    pub generated_at: DateTime<Utc>,
    pub total_nodes: usize,
    pub healthy_nodes: usize,
    pub offline_nodes: usize,
    pub quarantined_nodes: usize,
    pub total_active_worktrees: u32,
    pub total_tokens_saved: u64,
    #[serde(default)]
    pub total_merkle_commits: u64,
    pub total_gross_savings_usd: f64,
    /// 15% performance fee (rev-share) across the fleet.
    pub total_rev_share_usd: f64,
    /// 85% net savings to customers.
    pub total_net_savings_usd: f64,
}

// ─── Fleet coordinator ────────────────────────────────────────────────────────

pub struct FleetCoordinator {
    nodes: HashMap<String, FleetNode>,
    rev_share_pct: f64,
}

impl FleetCoordinator {
    pub const HEARTBEAT_TIMEOUT_SECONDS: i64 = 60;

    pub fn new() -> Self {
        Self {
            nodes: HashMap::new(),
            rev_share_pct: 15.0,
        }
    }

    fn node_key(tenant_id: &str, node_id: &str) -> String {
        if tenant_id.is_empty() {
            node_id.to_string()
        } else {
            format!("{tenant_id}::{node_id}")
        }
    }

    /// Ingest a heartbeat from a node. Creates or updates the node record
    /// using latest-snapshot semantics (no per-health-check aggregation).
    pub fn ingest_heartbeat(&mut self, packet: HeartbeatPacket) -> Result<()> {
        let key = Self::node_key(&packet.tenant_id, &packet.node_id);
        if let Some(entry) = self.nodes.get_mut(&key) {
            entry.last_seen = packet.timestamp;
            entry.total_tokens_saved = packet.tokens_saved_delta;
            entry.total_gross_savings_usd = packet.gross_savings_usd_delta;
            entry.merkle_commits = packet.merkle_commits;
            entry.active_worktrees = packet.active_worktrees;
            entry.license_id = packet.license_id;
            entry.status = FleetNodeStatus::Healthy;
        } else {
            self.nodes.insert(key, FleetNode::from_heartbeat(&packet));
        }
        Ok(())
    }

    /// Mark any nodes that haven't sent a heartbeat in >60 seconds as OFFLINE.
    pub fn evaluate_liveness(&mut self) {
        for node in self.nodes.values_mut() {
            if node.status == FleetNodeStatus::Healthy && node.is_stale() {
                node.status = FleetNodeStatus::Offline;
            }
        }
    }

    pub fn quarantine_node(&mut self, node_id: &str) {
        if let Some(node) = self.nodes.get_mut(node_id) {
            node.status = FleetNodeStatus::Quarantined;
        }
    }

    /// Returns all nodes with a specific status.
    pub fn nodes_with_status(&self, status: &FleetNodeStatus) -> Vec<&FleetNode> {
        self.nodes.values().filter(|n| &n.status == status).collect()
    }

    /// Generate a FinOps fleet rollup report.
    pub fn generate_report(&self) -> FleetReport {
        let total_nodes = self.nodes.len();
        let healthy = self.nodes_with_status(&FleetNodeStatus::Healthy).len();
        let offline = self.nodes_with_status(&FleetNodeStatus::Offline).len();
        let quarantined = self.nodes_with_status(&FleetNodeStatus::Quarantined).len();

        let total_worktrees: u32 = self.nodes.values().map(|n| n.active_worktrees).sum();
        let total_tokens: u64 = self.nodes.values().map(|n| n.total_tokens_saved).sum();
        let total_merkle: u64 = self.nodes.values().map(|n| n.merkle_commits).sum();
        let gross_usd: f64 = self.nodes.values().map(|n| n.total_gross_savings_usd).sum();
        let rev_share = gross_usd * (self.rev_share_pct / 100.0);
        let net_usd = gross_usd - rev_share;

        FleetReport {
            generated_at: Utc::now(),
            total_nodes,
            healthy_nodes: healthy,
            offline_nodes: offline,
            quarantined_nodes: quarantined,
            total_active_worktrees: total_worktrees,
            total_tokens_saved: total_tokens,
            total_merkle_commits: total_merkle,
            total_gross_savings_usd: gross_usd,
            total_rev_share_usd: rev_share,
            total_net_savings_usd: net_usd,
        }
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn nodes_for_tenant(&self, tenant_id: &str) -> Vec<&FleetNode> {
        self.nodes
            .values()
            .filter(|n| n.tenant_id == tenant_id)
            .collect()
    }

    pub fn tenant_node_count(&self, tenant_id: &str) -> usize {
        self.nodes_for_tenant(tenant_id).len()
    }

    pub fn has_node_for_tenant(&self, tenant_id: &str, node_id: &str) -> bool {
        self.nodes
            .contains_key(&Self::node_key(tenant_id, node_id))
    }

    pub fn generate_report_for_tenant(&self, tenant_id: &str) -> FleetReport {
        let tenant_nodes = self.nodes_for_tenant(tenant_id);
        let total_nodes = tenant_nodes.len();
        let healthy = tenant_nodes
            .iter()
            .filter(|n| n.status == FleetNodeStatus::Healthy)
            .count();
        let offline = tenant_nodes
            .iter()
            .filter(|n| n.status == FleetNodeStatus::Offline)
            .count();
        let quarantined = tenant_nodes
            .iter()
            .filter(|n| n.status == FleetNodeStatus::Quarantined)
            .count();
        let total_worktrees: u32 = tenant_nodes.iter().map(|n| n.active_worktrees).sum();
        let total_tokens: u64 = tenant_nodes.iter().map(|n| n.total_tokens_saved).sum();
        let total_merkle: u64 = tenant_nodes.iter().map(|n| n.merkle_commits).sum();
        let gross_usd: f64 = tenant_nodes.iter().map(|n| n.total_gross_savings_usd).sum();
        let rev_share = gross_usd * (self.rev_share_pct / 100.0);
        let net_usd = gross_usd - rev_share;

        FleetReport {
            generated_at: Utc::now(),
            total_nodes,
            healthy_nodes: healthy,
            offline_nodes: offline,
            quarantined_nodes: quarantined,
            total_active_worktrees: total_worktrees,
            total_tokens_saved: total_tokens,
            total_merkle_commits: total_merkle,
            total_gross_savings_usd: gross_usd,
            total_rev_share_usd: rev_share,
            total_net_savings_usd: net_usd,
        }
    }
}

impl Default for FleetCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn make_packet(node_id: &str, tokens: u64, usd: f64) -> HeartbeatPacket {
        HeartbeatPacket {
            node_id: node_id.to_string(),
            hostname: format!("{node_id}.local"),
            tenant_id: String::new(),
            license_id: String::new(),
            timestamp: Utc::now(),
            cpu_load_pct: 12.5,
            mem_used_mb: 1024,
            active_worktrees: 2,
            tokens_saved_delta: tokens,
            gross_savings_usd_delta: usd,
            merkle_commits: 42,
        }
    }

    #[test]
    fn ingest_heartbeat_registers_node() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("node_01", 50_000, 0.15)).unwrap();
        assert_eq!(coord.node_count(), 1);
        let node = coord.nodes.get("node_01").unwrap();
        assert_eq!(node.status, FleetNodeStatus::Healthy);
    }

    #[test]
    fn report_aggregates_finops_metrics() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("node_01", 100_000, 0.30)).unwrap();
        coord.ingest_heartbeat(make_packet("node_02", 200_000, 0.60)).unwrap();
        let report = coord.generate_report();
        assert_eq!(report.total_tokens_saved, 300_000);
        assert!((report.total_gross_savings_usd - 0.90).abs() < 1e-9);
        assert!((report.total_rev_share_usd - 0.135).abs() < 1e-9);
        assert!((report.total_net_savings_usd - 0.765).abs() < 1e-9);
    }

    #[test]
    fn tenant_isolation_separates_nodes_and_reports() {
        let mut coord = FleetCoordinator::new();
        let mut p1 = make_packet("node_01", 10_000, 0.03);
        p1.tenant_id = "tenant_a".to_string();
        p1.license_id = "nblic_a".to_string();

        let mut p2 = make_packet("node_01", 25_000, 0.08);
        p2.tenant_id = "tenant_b".to_string();
        p2.license_id = "nblic_b".to_string();

        coord.ingest_heartbeat(p1).unwrap();
        coord.ingest_heartbeat(p2).unwrap();

        assert_eq!(coord.node_count(), 2);
        assert_eq!(coord.tenant_node_count("tenant_a"), 1);
        assert_eq!(coord.tenant_node_count("tenant_b"), 1);
        assert_eq!(coord.generate_report_for_tenant("tenant_a").total_tokens_saved, 10_000);
        assert_eq!(coord.generate_report_for_tenant("tenant_b").total_tokens_saved, 25_000);
    }

    #[test]
    fn latest_heartbeat_replaces_snapshot_without_double_counting() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("node_01", 100_000, 0.30)).unwrap();
        coord.ingest_heartbeat(make_packet("node_01", 100_000, 0.30)).unwrap();
        let node = coord.nodes.get("node_01").unwrap();
        assert_eq!(node.total_tokens_saved, 100_000);
        assert!((node.total_gross_savings_usd - 0.30).abs() < 1e-9);
        assert_eq!(node.merkle_commits, 42);
    }

    #[test]
    fn stale_node_becomes_offline() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("node_stale", 0, 0.0)).unwrap();
        // Manually backdate last_seen
        if let Some(n) = coord.nodes.get_mut("node_stale") {
            n.last_seen = Utc::now() - Duration::seconds(90);
        }
        coord.evaluate_liveness();
        let node = coord.nodes.get("node_stale").unwrap();
        assert_eq!(node.status, FleetNodeStatus::Offline);
    }

    #[test]
    fn quarantine_node_sets_quarantined_status() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("node_bad", 0, 0.0)).unwrap();
        coord.quarantine_node("node_bad");
        assert_eq!(coord.nodes["node_bad"].status, FleetNodeStatus::Quarantined);
    }

    #[test]
    fn rev_share_is_15_percent() {
        let mut coord = FleetCoordinator::new();
        coord.ingest_heartbeat(make_packet("n", 0, 100.0)).unwrap();
        let report = coord.generate_report();
        assert!((report.total_rev_share_usd - 15.0).abs() < 1e-9);
        assert!((report.total_net_savings_usd - 85.0).abs() < 1e-9);
    }
}
