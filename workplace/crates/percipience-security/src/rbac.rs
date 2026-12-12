/// Multi-tenant RBAC / ReBAC — Rust port of `workplace/core/security_mesh_engine.py` (§5.1)
///
/// Implements the RBAC hierarchy (Owner > Admin > Operator > Auditor) and
/// a lightweight OpenFGA-compatible ReBAC tuple store with batch evaluation.
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

// ─── Role hierarchy ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Auditor = 1,
    Operator = 2,
    Admin = 3,
    Owner = 4,
}

impl Role {
    pub fn from_str(s: &str) -> Result<Self> {
        match s.to_lowercase().as_str() {
            "auditor" => Ok(Role::Auditor),
            "operator" => Ok(Role::Operator),
            "admin" => Ok(Role::Admin),
            "owner" => Ok(Role::Owner),
            _ => bail!("Unknown role: {}", s),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Auditor => "auditor",
            Role::Operator => "operator",
            Role::Admin => "admin",
            Role::Owner => "owner",
        }
    }

    /// Returns true if this role has at least the privilege level of `required`.
    pub fn has_privilege(&self, required: Role) -> bool {
        *self >= required
    }
}

// ─── Permission set ───────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Permission(pub String);

impl Permission {
    pub fn new(s: impl Into<String>) -> Self {
        Self(s.into())
    }
}

pub fn permissions_for_role(role: Role) -> HashSet<Permission> {
    let mut perms = HashSet::new();
    // Additive: each role inherits the previous tier's permissions.
    if role >= Role::Auditor {
        perms.insert(Permission::new("audit:read"));
        perms.insert(Permission::new("ledger:read"));
        perms.insert(Permission::new("observability:read"));
    }
    if role >= Role::Operator {
        perms.insert(Permission::new("gate:run"));
        perms.insert(Permission::new("worktree:acquire"));
        perms.insert(Permission::new("worktree:release"));
        perms.insert(Permission::new("agent:run"));
    }
    if role >= Role::Admin {
        perms.insert(Permission::new("policy:write"));
        perms.insert(Permission::new("tenant:configure"));
        perms.insert(Permission::new("agent:create"));
        perms.insert(Permission::new("hitl:resolve"));
        perms.insert(Permission::new("worm:read"));
    }
    if role >= Role::Owner {
        perms.insert(Permission::new("tenant:provision"));
        perms.insert(Permission::new("license:mint"));
        perms.insert(Permission::new("tier:upgrade"));
        perms.insert(Permission::new("worm:write"));
        perms.insert(Permission::new("kms:manage"));
    }
    perms
}

// ─── ReBAC tuple ─────────────────────────────────────────────────────────────

/// A single OpenFGA-compatible authorization tuple.
/// Format: `(entity_type:entity_id)#relation@(subject_type:subject_id)` within a tenant.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct RebacTuple {
    pub tenant_id: String,
    pub entity_type: String,
    pub entity_id: String,
    pub relation: String,
    pub subject_type: String,
    pub subject_id: String,
}

impl RebacTuple {
    pub fn new(
        tenant_id: impl Into<String>,
        entity_type: impl Into<String>,
        entity_id: impl Into<String>,
        relation: impl Into<String>,
        subject_type: impl Into<String>,
        subject_id: impl Into<String>,
    ) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            entity_type: entity_type.into(),
            entity_id: entity_id.into(),
            relation: relation.into(),
            subject_type: subject_type.into(),
            subject_id: subject_id.into(),
        }
    }

    pub fn canonical_key(&self) -> String {
        format!(
            "{}::{}:{}#{}@{}:{}",
            self.tenant_id,
            self.entity_type,
            self.entity_id,
            self.relation,
            self.subject_type,
            self.subject_id,
        )
    }
}

// ─── RBAC / ReBAC store ───────────────────────────────────────────────────────

#[derive(Default)]
pub struct RbacStore {
    /// tenant_id → user_id → Role
    role_assignments: HashMap<String, HashMap<String, Role>>,
    /// Set of canonical ReBAC tuple keys
    rebac_tuples: HashSet<String>,
}

impl RbacStore {
    pub fn new() -> Self {
        Self::default()
    }

    // ── RBAC ──────────────────────────────────────────────────────────────────

    pub fn assign_role(&mut self, tenant_id: &str, user_id: &str, role: Role) {
        self.role_assignments
            .entry(tenant_id.to_string())
            .or_default()
            .insert(user_id.to_string(), role);
    }

    pub fn get_role(&self, tenant_id: &str, user_id: &str) -> Option<Role> {
        self.role_assignments
            .get(tenant_id)?
            .get(user_id)
            .copied()
    }

    /// Returns true if `user_id` in `tenant_id` holds at least `required_role`.
    pub fn check_role(&self, tenant_id: &str, user_id: &str, required_role: Role) -> bool {
        self.get_role(tenant_id, user_id)
            .map(|r| r.has_privilege(required_role))
            .unwrap_or(false)
    }

    /// Returns all permissions for `user_id` in `tenant_id`.
    pub fn get_permissions(&self, tenant_id: &str, user_id: &str) -> HashSet<Permission> {
        self.get_role(tenant_id, user_id)
            .map(permissions_for_role)
            .unwrap_or_default()
    }

    /// Checks whether `user_id` holds a specific permission string.
    pub fn has_permission(&self, tenant_id: &str, user_id: &str, permission: &str) -> bool {
        self.get_permissions(tenant_id, user_id)
            .contains(&Permission::new(permission))
    }

    // ── ReBAC ─────────────────────────────────────────────────────────────────

    pub fn write_tuple(&mut self, tuple: RebacTuple) {
        self.rebac_tuples.insert(tuple.canonical_key());
    }

    pub fn delete_tuple(&mut self, tuple: &RebacTuple) {
        self.rebac_tuples.remove(&tuple.canonical_key());
    }

    /// Direct tuple check (non-transitive).
    pub fn check_tuple(&self, tuple: &RebacTuple) -> bool {
        self.rebac_tuples.contains(&tuple.canonical_key())
    }

    /// Batch check — returns a map of tuple canonical key → bool.
    pub fn check_batch(&self, tuples: &[RebacTuple]) -> HashMap<String, bool> {
        tuples
            .iter()
            .map(|t| (t.canonical_key(), self.check_tuple(t)))
            .collect()
    }
}

// ─── Authorization gate ───────────────────────────────────────────────────────

pub struct AuthorizationGate<'a> {
    store: &'a RbacStore,
}

impl<'a> AuthorizationGate<'a> {
    pub fn new(store: &'a RbacStore) -> Self {
        Self { store }
    }

    /// Enforce that `user_id` has at least `required_role` in `tenant_id`, or return Err.
    pub fn require_role(
        &self,
        tenant_id: &str,
        user_id: &str,
        required_role: Role,
    ) -> Result<()> {
        if !self.store.check_role(tenant_id, user_id, required_role) {
            bail!(
                "Authorization denied: user '{}' in tenant '{}' does not have role '{}'",
                user_id,
                tenant_id,
                required_role.as_str(),
            );
        }
        Ok(())
    }

    /// Enforce that `user_id` has `permission` in `tenant_id`, or return Err.
    pub fn require_permission(
        &self,
        tenant_id: &str,
        user_id: &str,
        permission: &str,
    ) -> Result<()> {
        if !self.store.has_permission(tenant_id, user_id, permission) {
            bail!(
                "Authorization denied: user '{}' in tenant '{}' lacks permission '{}'",
                user_id,
                tenant_id,
                permission,
            );
        }
        Ok(())
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_store() -> RbacStore {
        let mut store = RbacStore::new();
        store.assign_role("tenant_acme", "alice", Role::Owner);
        store.assign_role("tenant_acme", "bob", Role::Operator);
        store.assign_role("tenant_acme", "carol", Role::Auditor);
        store
    }

    #[test]
    fn owner_has_all_privileges() {
        let store = setup_store();
        assert!(store.check_role("tenant_acme", "alice", Role::Owner));
        assert!(store.check_role("tenant_acme", "alice", Role::Admin));
        assert!(store.check_role("tenant_acme", "alice", Role::Operator));
        assert!(store.check_role("tenant_acme", "alice", Role::Auditor));
    }

    #[test]
    fn operator_cannot_mint_license() {
        let store = setup_store();
        // license:mint is Owner-only
        assert!(!store.has_permission("tenant_acme", "bob", "license:mint"));
    }

    #[test]
    fn auditor_can_read_ledger() {
        let store = setup_store();
        assert!(store.has_permission("tenant_acme", "carol", "ledger:read"));
    }

    #[test]
    fn auditor_cannot_run_gate() {
        let store = setup_store();
        assert!(!store.check_role("tenant_acme", "carol", Role::Operator));
        assert!(!store.has_permission("tenant_acme", "carol", "gate:run"));
    }

    #[test]
    fn rebac_tuple_write_and_check() {
        let mut store = RbacStore::new();
        let tuple = RebacTuple::new(
            "tenant_acme",
            "repository",
            "repo_core",
            "writer",
            "user",
            "alice",
        );
        store.write_tuple(tuple.clone());
        assert!(store.check_tuple(&tuple));
    }

    #[test]
    fn rebac_tuple_delete() {
        let mut store = RbacStore::new();
        let tuple = RebacTuple::new("t", "doc", "d1", "viewer", "user", "u1");
        store.write_tuple(tuple.clone());
        store.delete_tuple(&tuple);
        assert!(!store.check_tuple(&tuple));
    }

    #[test]
    fn auth_gate_enforces_role() {
        let store = setup_store();
        let gate = AuthorizationGate::new(&store);
        assert!(gate.require_role("tenant_acme", "alice", Role::Owner).is_ok());
        assert!(gate.require_role("tenant_acme", "carol", Role::Admin).is_err());
    }

    #[test]
    fn auth_gate_enforces_permission() {
        let store = setup_store();
        let gate = AuthorizationGate::new(&store);
        assert!(gate.require_permission("tenant_acme", "alice", "kms:manage").is_ok());
        assert!(gate.require_permission("tenant_acme", "bob", "kms:manage").is_err());
    }

    #[test]
    fn cross_tenant_isolation() {
        let store = setup_store();
        // alice is owner in tenant_acme but unknown in tenant_other
        assert!(!store.check_role("tenant_other", "alice", Role::Auditor));
    }
}
