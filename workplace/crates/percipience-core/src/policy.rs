/// Policy engine — Rust port of `workplace/core/project_policy_engine.py` (§5.1)
///
/// Implements the Zero-Dial Convention-Over-Configuration architecture
/// (Solution Simplification Plan: TODO-SIMP-03). All invariant values are
/// codified as associated constants; callers set only the 5-point control surface.
use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};

// ─── Invariant constants (non-configurable per Zero-Dial Standard) ────────────

/// Certified 15/25/35/10/15 attention budget distribution.
pub const ATTENTION_PERSONA_PCT: f32 = 15.0;
pub const ATTENTION_CONTRACTS_PCT: f32 = 25.0;
pub const ATTENTION_AST_PCT: f32 = 35.0;
pub const ATTENTION_MEMORY_PCT: f32 = 10.0;
pub const ATTENTION_HEADROOM_PCT: f32 = 15.0;

/// Maximum bounded TDD / self-healing turns (3-turn convergence theorem).
pub const MAX_HEALING_TURNS: u8 = 3;

/// Statistical flaky-test variance threshold (15% failure rate across 3 runs).
pub const FLAKY_VARIANCE_THRESHOLD: f32 = 0.15;

/// Minimum composite 6-vector parity score required for gate pass.
pub const MIN_PARITY_SCORE: f32 = 0.85;

// ─── 5-point control surface ─────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OperatingMode {
    Development,
    Production,
}

impl Default for OperatingMode {
    fn default() -> Self {
        Self::Production
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VcsRepository {
    pub url: String,
    pub default_branch: String,
}

impl Default for VcsRepository {
    fn default() -> Self {
        Self {
            url: String::new(),
            default_branch: "main".to_string(),
        }
    }
}

/// The complete project policy — only 5 fields, all invariants are getters.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectPolicy {
    pub tenant_id: String,
    pub project_id: String,
    #[serde(default)]
    pub environment: OperatingMode,
    #[serde(default)]
    pub vcs_repository: VcsRepository,
    #[serde(default)]
    pub hitl_quarantine_webhook: Option<String>,
}

impl ProjectPolicy {
    pub fn new(tenant_id: impl Into<String>, project_id: impl Into<String>) -> Self {
        Self {
            tenant_id: tenant_id.into(),
            project_id: project_id.into(),
            environment: OperatingMode::Production,
            vcs_repository: VcsRepository::default(),
            hitl_quarantine_webhook: None,
        }
    }

    // ── Invariant getters (zero-dial — values never configurable) ────────────

    pub fn get_attention_quotas(&self) -> AttentionQuotas {
        AttentionQuotas {
            persona_invariants_pct: ATTENTION_PERSONA_PCT,
            contracts_schemas_pct: ATTENTION_CONTRACTS_PCT,
            ast_codebase_pct: ATTENTION_AST_PCT,
            memory_trajectories_pct: ATTENTION_MEMORY_PCT,
            reserved_output_pct: ATTENTION_HEADROOM_PCT,
        }
    }

    pub fn get_self_healing_sla(&self) -> SelfHealingSla {
        SelfHealingSla {
            max_turns: MAX_HEALING_TURNS,
            flaky_variance_threshold: FLAKY_VARIANCE_THRESHOLD,
            wire_contract_rule: match self.environment {
                OperatingMode::Production => WireContractRule::StrictBlock,
                OperatingMode::Development => WireContractRule::AllowAdditiveWarn,
            },
        }
    }

    pub fn get_ast_pruning_policy(&self) -> AstPruningPolicy {
        AstPruningPolicy {
            mode: AstPruningMode::AutonomousSkeleton,
            target_reduction_pct_min: 70.0,
            target_reduction_pct_max: 85.0,
        }
    }

    pub fn get_cognitive_routing_policy(&self) -> CognitiveRoutingPolicy {
        CognitiveRoutingPolicy {
            tier_a_tasks: vec![
                "architecture".into(),
                "security".into(),
                "contract_migration".into(),
                "schema_evolution".into(),
            ],
            tier_b_tasks: vec![
                "diffs".into(),
                "scaffolding".into(),
                "test_generation".into(),
                "doc_sync".into(),
            ],
        }
    }

    /// Validate that required fields are populated.
    pub fn validate(&self) -> Result<()> {
        if self.tenant_id.is_empty() {
            bail!("ProjectPolicy: tenant_id must not be empty");
        }
        if self.project_id.is_empty() {
            bail!("ProjectPolicy: project_id must not be empty");
        }
        Ok(())
    }
}

// ─── Value types returned by invariant getters ────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AttentionQuotas {
    pub persona_invariants_pct: f32,
    pub contracts_schemas_pct: f32,
    pub ast_codebase_pct: f32,
    pub memory_trajectories_pct: f32,
    pub reserved_output_pct: f32,
}

impl AttentionQuotas {
    pub fn sum(&self) -> f32 {
        self.persona_invariants_pct
            + self.contracts_schemas_pct
            + self.ast_codebase_pct
            + self.memory_trajectories_pct
            + self.reserved_output_pct
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum WireContractRule {
    StrictBlock,
    AllowAdditiveWarn,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfHealingSla {
    pub max_turns: u8,
    pub flaky_variance_threshold: f32,
    pub wire_contract_rule: WireContractRule,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AstPruningMode {
    AutonomousSkeleton,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AstPruningPolicy {
    pub mode: AstPruningMode,
    pub target_reduction_pct_min: f32,
    pub target_reduction_pct_max: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveRoutingPolicy {
    pub tier_a_tasks: Vec<String>,
    pub tier_b_tasks: Vec<String>,
}

// ─── Policy engine (loads, validates, caches) ────────────────────────────────

pub struct PolicyEngine {
    policy: ProjectPolicy,
}

impl PolicyEngine {
    pub fn from_policy(policy: ProjectPolicy) -> Result<Self> {
        policy.validate()?;
        Ok(Self { policy })
    }

    pub fn from_json(json: &str) -> Result<Self> {
        let policy: ProjectPolicy = serde_json::from_str(json)?;
        Self::from_policy(policy)
    }

    pub fn policy(&self) -> &ProjectPolicy {
        &self.policy
    }

    pub fn is_production(&self) -> bool {
        self.policy.environment == OperatingMode::Production
    }

    pub fn attention_quotas(&self) -> AttentionQuotas {
        self.policy.get_attention_quotas()
    }

    pub fn self_healing_sla(&self) -> SelfHealingSla {
        self.policy.get_self_healing_sla()
    }
}

// ─── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attention_quotas_sum_to_100() {
        let policy = ProjectPolicy::new("tenant_acme", "proj_core");
        let q = policy.get_attention_quotas();
        assert!(
            (q.sum() - 100.0).abs() < f32::EPSILON * 10.0,
            "Attention quotas must sum to exactly 100%, got {}",
            q.sum()
        );
    }

    #[test]
    fn production_mode_enforces_strict_block() {
        let mut policy = ProjectPolicy::new("tenant_acme", "proj_core");
        policy.environment = OperatingMode::Production;
        let sla = policy.get_self_healing_sla();
        assert_eq!(sla.wire_contract_rule, WireContractRule::StrictBlock);
        assert_eq!(sla.max_turns, MAX_HEALING_TURNS);
    }

    #[test]
    fn development_mode_allows_additive_warn() {
        let mut policy = ProjectPolicy::new("tenant_acme", "proj_core");
        policy.environment = OperatingMode::Development;
        let sla = policy.get_self_healing_sla();
        assert_eq!(sla.wire_contract_rule, WireContractRule::AllowAdditiveWarn);
    }

    #[test]
    fn ast_pruning_is_autonomous_skeleton_mode() {
        let policy = ProjectPolicy::new("tenant_acme", "proj_core");
        let ast = policy.get_ast_pruning_policy();
        assert_eq!(ast.mode, AstPruningMode::AutonomousSkeleton);
        assert!(ast.target_reduction_pct_min >= 70.0);
    }

    #[test]
    fn validation_rejects_empty_tenant_id() {
        let policy = ProjectPolicy::new("", "proj_core");
        assert!(policy.validate().is_err());
    }

    #[test]
    fn engine_from_json_round_trip() {
        let json = r#"{
            "tenant_id": "tenant_acme",
            "project_id": "proj_alpha",
            "environment": "production"
        }"#;
        let engine = PolicyEngine::from_json(json).unwrap();
        assert!(engine.is_production());
        assert_eq!(engine.attention_quotas().sum().round() as u32, 100);
    }
}
