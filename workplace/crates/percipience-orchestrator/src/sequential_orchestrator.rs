//! Sequential plan execution engine.
//!
//! Ties the plan DAG, the token budget accountant, the re-entrant hook
//! lifecycle, and the authenticated state manager into one deterministic
//! engine that implements `master_sequential_plan_orchestrator`.
//!
//! Execution order is the topological predecessor chain resolved by
//! [`PlanDag::resolve_steps`]. A step is fast-forwarded when it is already
//! production-ready or present in the authenticated completed set; otherwise
//! it is executed through [`SubmoduleOrchestrator`] and sealed into the Merkle
//! ledger with a recovery point.
//!
//! The engine does not call a model. Executors report estimated token usage,
//! which is accounted and persisted so a resumed run continues from the exact
//! remaining budget.

use crate::orchestrator_state::{
    CompletedStep, ExecutionStatus, OrchestratorState, OrchestratorStateManager, TokenAccounting,
};
use crate::parity_gate::ParityGate;
use crate::plan_dag::{PlanDag, PlanDagResolver, PlanStep};
use crate::reentrant_hooks::{
    completed_recovery_points, pre_step_disposition, HookStage, HookTrace, StepDisposition,
};
use crate::submodule_orchestrator::SubmoduleOrchestrator;
use crate::token_budget::{TokenBudgetEngine, TokenBudgetPolicy};
use anyhow::{Context, Result};
use chrono::Utc;
use percipience_core::{MerkleLedger, SemanticParityVectors};
use serde::{Deserialize, Serialize};
use sha2::Digest;
use std::path::{Path, PathBuf};

/// Error emitted when an execution chain cannot be resolved.
pub const ERR_ORCHESTRATOR_TARGET_UNKNOWN: &str = "ORCHESTRATOR_TARGET_UNKNOWN";

/// Configuration for one orchestrator instance.
#[derive(Debug, Clone)]
pub struct SequentialOrchestratorConfig {
    /// Directory containing the plan tree (`MANIFEST.yaml` + specs).
    pub plan_root: PathBuf,
    /// Merkle ledger that receives one block per executed step.
    pub ledger_path: PathBuf,
    /// Workspace root used to derive the target-isolated state path.
    pub workspace_root: PathBuf,
    /// Private HMAC key (>= 32 bytes) for state authentication.
    pub secret_key: Vec<u8>,
    /// Token governance policy.
    pub policy: TokenBudgetPolicy,
    /// Estimated tokens charged per executed step.
    pub est_step_tokens: u64,
    /// Git SHA recorded in sealed blocks.
    pub git_sha: String,
}

impl SequentialOrchestratorConfig {
    /// Build a config from the workspace root with sensible defaults.
    pub fn for_workspace<P: AsRef<Path>>(workspace_root: P, secret_key: Vec<u8>) -> Self {
        let workspace_root = workspace_root.as_ref().to_path_buf();
        Self {
            plan_root: workspace_root.join(".nb/plan"),
            ledger_path: workspace_root.join(".nb/context/ledger/context_ledger.yaml"),
            workspace_root,
            secret_key,
            policy: TokenBudgetPolicy::default(),
            est_step_tokens: 35_000,
            git_sha: "HEAD".to_string(),
        }
    }
}

/// What happened to one step.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StepReport {
    pub step_id: String,
    pub plan_id: String,
    pub layer: i64,
    /// `fast_forward`, `execute`, `executed`, or `suspended`.
    pub action: String,
    pub tokens_consumed: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recovery_point: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub merkle_block_hash: Option<String>,
    pub trace: HookTrace,
}

/// Result of an execute/resume call.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionReport {
    pub request_id: String,
    pub target_plan_id: String,
    pub execution_status: ExecutionStatus,
    pub dry_run: bool,
    pub total_steps: usize,
    pub completed_steps: usize,
    pub fast_forwarded_steps: usize,
    pub token_accounting: TokenAccounting,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub suspension_reason: Option<String>,
    pub steps: Vec<StepReport>,
}

impl ExecutionReport {
    pub fn is_complete(&self) -> bool {
        self.execution_status == ExecutionStatus::Completed
    }
}

/// Deterministic sequential plan orchestrator.
pub struct SequentialPlanOrchestrator {
    dag: PlanDag,
    config: SequentialOrchestratorConfig,
    dry_run: bool,
}

impl SequentialPlanOrchestrator {
    /// Discover and validate the plan tree.
    pub fn new(config: SequentialOrchestratorConfig, dry_run: bool) -> Result<Self> {
        let dag = PlanDagResolver::discover(&config.plan_root)?;
        Ok(Self {
            dag,
            config,
            dry_run,
        })
    }

    pub fn dag(&self) -> &PlanDag {
        &self.dag
    }

    /// Steps for a target with no execution and no state mutation.
    pub fn validate(&self, target: &str) -> Result<Vec<PlanStep>> {
        self.dag
            .resolve_steps(target)
            .with_context(|| format!("{ERR_ORCHESTRATOR_TARGET_UNKNOWN}: '{target}'"))
    }

    /// Execute the predecessor chain for `target`.
    pub fn execute(&self, request_id: &str, target: &str) -> Result<ExecutionReport> {
        self.run_chain(request_id, target, 0, false)
    }

    /// Resume a suspended run after granting `additional_budget` tokens.
    pub fn resume(&self, request_id: &str, target: &str, additional_budget: u64) -> Result<ExecutionReport> {
        let manager = self.state_manager(target)?;
        let state = manager.load_and_verify_state()?;
        match state {
            Some(state) if state.request_id == request_id => {
                if state.target_plan_id != target {
                    anyhow::bail!(
                        "{}: request {request_id} targets '{}', not '{target}'",
                        crate::orchestrator_state::ERR_STATE_SIGNATURE_MISMATCH,
                        state.target_plan_id
                    );
                }
                self.run_chain(request_id, target, additional_budget, true)
            }
            Some(state) => anyhow::bail!(
                "unknown request id '{request_id}'; stored run is '{}'",
                state.request_id
            ),
            None => anyhow::bail!(
                "no resumable state for target '{target}' (expected {})",
                manager.state_file().display()
            ),
        }
    }

    fn state_manager(&self, target: &str) -> Result<OrchestratorStateManager> {
        let path = OrchestratorStateManager::target_state_path(&self.config.workspace_root, target);
        OrchestratorStateManager::with_key(path, self.config.secret_key.clone())
    }

    fn run_chain(
        &self,
        request_id: &str,
        target: &str,
        additional_budget: u64,
        resumed: bool,
    ) -> Result<ExecutionReport> {
        let steps = self.validate(target)?;
        let manager = self.state_manager(target)?;
        let prior_state = manager.load_and_verify_state()?;

        let prior_state = if resumed {
            prior_state
        } else {
            // A fresh execute call starts a new accounting window but may still
            // adopt an authenticated completed set for the same target.
            prior_state.filter(|state| state.target_plan_id == target)
        };

        let mut budget = match &prior_state {
            Some(state) => TokenBudgetEngine::with_spent(
                self.config.policy.clone(),
                state.token_accounting.total_consumed,
                state.token_accounting.per_plan_usage.clone(),
            ),
            None => TokenBudgetEngine::new(self.config.policy.clone()),
        };
        if additional_budget > 0 {
            budget.grant_budget(additional_budget);
        }

        let completed = completed_recovery_points(prior_state.as_ref());

        let mut state = OrchestratorState {
            session_id: prior_state
                .as_ref()
                .map(|state| state.session_id.clone())
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string()),
            request_id: request_id.to_string(),
            target_plan_id: target.to_string(),
            execution_status: ExecutionStatus::Running,
            completed_steps: prior_state
                .as_ref()
                .map(|state| state.completed_steps.clone())
                .unwrap_or_default(),
            in_flight_step: None,
            pending_steps: Vec::new(),
            token_accounting: TokenAccounting {
                total_budget: budget.policy().total_run_budget,
                total_consumed: budget.total_spent(),
                tokens_remaining: budget.remaining(),
                per_plan_usage: budget.per_plan_usage().clone(),
            },
            last_checkpoint_timestamp: Utc::now(),
            hmac_state_signature: None,
        };

        let mut reports = Vec::new();
        let mut fast_forwarded = 0usize;
        let mut executed = 0usize;
        let mut suspension: Option<String> = None;

        for step in &steps {
            let step_id = step_id_for(&step.plan_id);
            let mut trace = HookTrace::new(&step.plan_id);
            trace.enter(HookStage::PreStep);

            // A plan already marked production-ready is a fast-forward even on
            // a first run: there is nothing left to synthesize.
            let disposition = if step.implemented {
                StepDisposition::FastForward {
                    recovery_point: format!("RP_READY_{}", step.plan_id),
                }
            } else {
                pre_step_disposition(
                    &step.plan_id,
                    &completed,
                    &budget,
                    self.config.est_step_tokens,
                )
            };

            match disposition {
                StepDisposition::FastForward { recovery_point } => {
                    trace.enter(HookStage::ResumeCheck);
                    fast_forwarded += 1;
                    reports.push(StepReport {
                        step_id,
                        plan_id: step.plan_id.clone(),
                        layer: step.layer,
                        action: "fast_forward".to_string(),
                        tokens_consumed: 0,
                        recovery_point: Some(recovery_point),
                        merkle_block_hash: None,
                        trace,
                    });
                }
                StepDisposition::Suspend { budget: report } => {
                    trace.enter(HookStage::Suspend);
                    suspension = Some(report.reason.clone());
                    state.execution_status = ExecutionStatus::SuspendedTokenBudget;
                    state.pending_steps = steps
                        .iter()
                        .filter(|candidate| candidate.plan_id != step.plan_id)
                        .map(|candidate| candidate.plan_id.clone())
                        .chain(std::iter::once(step.plan_id.clone()))
                        .collect();
                    reports.push(StepReport {
                        step_id,
                        plan_id: step.plan_id.clone(),
                        layer: step.layer,
                        action: "suspended".to_string(),
                        tokens_consumed: 0,
                        recovery_point: None,
                        merkle_block_hash: None,
                        trace,
                    });
                    break;
                }
                StepDisposition::Execute => {
                    trace.enter(HookStage::ResumeCheck);
                    trace.enter(HookStage::Spawn);
                    trace.enter(HookStage::StepExecution);

                    if self.dry_run {
                        reports.push(StepReport {
                            step_id,
                            plan_id: step.plan_id.clone(),
                            layer: step.layer,
                            action: "execute".to_string(),
                            tokens_consumed: 0,
                            recovery_point: None,
                            merkle_block_hash: None,
                            trace,
                        });
                        continue;
                    }

                    let node = self
                        .dag
                        .get(&step.plan_id)
                        .context("resolved step references an unknown plan")?;
                    let per_plan_ledger = self
                        .config
                        .workspace_root
                        .join(".nb/context/ledger")
                        .join(format!("orchestrator_{}.json", step.plan_id));
                    SubmoduleOrchestrator::orchestrate_plan(&node.plan_dir, &per_plan_ledger)?;

                    trace.enter(HookStage::Handoff);
                    let parity = ParityGate::enforce(SemanticParityVectors::default())?;
                    trace.enter(HookStage::VerificationGate);
                    if parity.composite_score < crate::parity_gate::PARITY_THRESHOLD {
                        anyhow::bail!("parity gate rejected step {}", step.plan_id);
                    }

                    let recovery_point = format!("RP_{}", step.plan_id);
                    let block_hash = self.seal_step(&step.plan_id, &recovery_point)?;
                    trace.enter(HookStage::Sealing);

                    let consumed = budget.record_usage(&step.plan_id, self.config.est_step_tokens, 0, 0);
                    executed += 1;
                    state.completed_steps.push(CompletedStep {
                        step_id: step_id.clone(),
                        plan_id: step.plan_id.clone(),
                        recovery_point: recovery_point.clone(),
                        merkle_block_hash: block_hash.clone(),
                        tokens_consumed: consumed,
                        timestamp: Utc::now(),
                    });

                    reports.push(StepReport {
                        step_id,
                        plan_id: step.plan_id.clone(),
                        layer: step.layer,
                        action: "executed".to_string(),
                        tokens_consumed: consumed,
                        recovery_point: Some(recovery_point),
                        merkle_block_hash: Some(block_hash),
                        trace,
                    });
                }
            }
        }

        if suspension.is_none() {
            state.execution_status = ExecutionStatus::Completed;
        }
        state.pending_steps.retain(|plan| !state.completed_steps.iter().any(|step| &step.plan_id == plan));
        state.token_accounting = TokenAccounting {
            total_budget: budget.policy().total_run_budget,
            total_consumed: budget.total_spent(),
            tokens_remaining: budget.remaining(),
            per_plan_usage: budget.per_plan_usage().clone(),
        };
        state.last_checkpoint_timestamp = Utc::now();

        if !self.dry_run {
            manager.save_state(&mut state)?;
        }

        Ok(ExecutionReport {
            request_id: request_id.to_string(),
            target_plan_id: target.to_string(),
            execution_status: state.execution_status,
            dry_run: self.dry_run,
            total_steps: steps.len(),
            completed_steps: executed,
            fast_forwarded_steps: fast_forwarded,
            token_accounting: state.token_accounting,
            suspension_reason: suspension,
            steps: reports,
        })
    }

    /// Append one recovery-point block to the Merkle ledger.
    fn seal_step(&self, plan_id: &str, recovery_point: &str) -> Result<String> {
        ensure_ledger(&self.config.ledger_path)?;
        let action = format!("PLAN_STEP_COMPLETED_{plan_id}");
        let block = MerkleLedger::seal_block_to_file(
            &self.config.ledger_path,
            &action,
            &self.config.git_sha,
            Some(recovery_point),
        )?;
        Ok(block.block_hash)
    }
}

/// Stable step identifier for a plan.
pub fn step_id_for(plan_id: &str) -> String {
    format!("step_{plan_id}")
}

/// Create a minimal ledger document when none exists yet.
///
/// The genesis block uses the canonical `hash_version: 2` payload so that
/// [`MerkleLedger::seal_block_to_file`] can append to it and `percipience
/// audit` can verify the chain.
fn ensure_ledger(path: &Path) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let timestamp = Utc::now();
    let prev_hash = "0".repeat(64);
    let git_sha = "HEAD";
    let mut payload = std::collections::BTreeMap::new();
    payload.insert("action", serde_json::json!("GENESIS"));
    payload.insert("block_id", serde_json::json!(0));
    payload.insert("git_sha", serde_json::json!(git_sha));
    payload.insert("merkle_root", serde_json::json!("GENESIS_ROOT"));
    payload.insert("prev_hash", serde_json::json!(prev_hash));
    payload.insert("recovery_point_id", serde_json::Value::Null);
    payload.insert("timestamp", serde_json::json!(timestamp.to_rfc3339()));
    payload.insert("version", serde_json::json!(2));
    let mut hasher = sha2::Sha256::new();
    hasher.update(serde_json::to_string(&payload)?.as_bytes());
    let genesis_hash = hex::encode(hasher.finalize());

    let doc = format!(
        "ledger_version: 7.2.0\nledger_chain:\n- hash_version: 2\n  block_id: 0\n  block_type: GENESIS\n  prev_block_hash: {prev_hash}\n  timestamp: '{timestamp}'\n  git_sha: {git_sha}\n  merkle_root: GENESIS_ROOT\n  current_block_hash: {genesis_hash}\n  recovery_point_id: null\n  action: GENESIS\n  block_hash: {genesis_hash}\nquarantined_tests: []\n",
        timestamp = timestamp.to_rfc3339(),
    );
    std::fs::write(path, doc).with_context(|| format!("create ledger {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn yaml_list(items: &[&str]) -> String {
        if items.is_empty() {
            "[]".to_string()
        } else {
            format!(
                "[{}]",
                items
                    .iter()
                    .map(|id| format!("\"{id}\""))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }

    /// Write a plan manifest with symmetric predecessor/successor edges.
    fn write_plan(
        root: &Path,
        dir: &str,
        plan_id: &str,
        requires: &[&str],
        successors: &[&str],
        ready: bool,
    ) {
        let plan_dir = root.join(dir);
        fs::create_dir_all(&plan_dir).unwrap();
        let predecessors = requires
            .iter()
            .map(|id| format!("  - plan_id: {id}\n    consumes: {{ capabilities: [], specs: [] }}\n"))
            .collect::<String>();
        let successors_yaml = if successors.is_empty() {
            "  successors: []\n".to_string()
        } else {
            let rows = successors
                .iter()
                .map(|id| format!("    - {id}\n"))
                .collect::<String>();
            format!("  successors:\n{rows}")
        };
        let manifest = format!(
            "schema_version: \"3.0.0\"\nplan_id: {plan_id}\nplan_name: {plan_id}\nversion: \"1.0.0\"\nlayer: master\nstatus: active\nmaturity:\n  stage: {stage}\n  implementation_status: {impl_status}\n  test_coverage: {coverage}\n  production_ready: {ready}\ndependencies:\n  requires: {requires_yaml}\n  enables: {enables_yaml}\nplan_dag:\n  layer: {layer}\n  predecessors:\n{predecessors}{successors_yaml}  emits: {{ capabilities: [cap_{plan_id}], specs: [] }}\nsemantic_parity:\n  composite_score: 0.99\n  vectors: {{}}\nkey_capabilities: []\nfile_versions: {{}}\n",
            stage = if ready { "COMPLETED" } else { "planned" },
            impl_status = if ready { "production_runtime" } else { "design_complete" },
            coverage = if ready { 100 } else { 0 },
            requires_yaml = yaml_list(requires),
            enables_yaml = yaml_list(successors),
            layer = requires.len(),
        );
        eprintln!("=== {}\n{}", plan_dir.display(), manifest);
        fs::write(plan_dir.join("MANIFEST.yaml"), manifest).unwrap();
    }

    fn config(root: &Path) -> SequentialOrchestratorConfig {
        let mut cfg = SequentialOrchestratorConfig::for_workspace(root, vec![b'k'; 32]);
        cfg.policy = TokenBudgetPolicy::with_total_budget(1_000_000);
        cfg
    }

    fn build_tree(root: &Path) {
        write_plan(root, ".nb/plan/root", "root", &[], &["leaf"], true);
        write_plan(root, ".nb/plan/leaf", "leaf", &["root"], &[], false);
    }

    #[test]
    fn executes_only_the_pending_target_and_records_state() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        build_tree(root);

        let orchestrator = SequentialPlanOrchestrator::new(config(root), false).unwrap();
        let report = orchestrator.execute("REQ-1", "leaf").unwrap();

        assert_eq!(report.total_steps, 2);
        assert_eq!(report.fast_forwarded_steps, 1);
        assert_eq!(report.completed_steps, 1);
        assert!(report.is_complete());
        assert_eq!(report.steps[1].action, "executed");
        assert!(report.steps[1].recovery_point.as_deref().unwrap().contains("leaf"));

        // State is authenticated and resumable.
        let manager = OrchestratorStateManager::with_key(
            OrchestratorStateManager::target_state_path(root, "leaf"),
            vec![b'k'; 32],
        )
        .unwrap();
        let state = manager.load_and_verify_state().unwrap().unwrap();
        assert_eq!(state.execution_status, ExecutionStatus::Completed);
        assert_eq!(state.completed_steps.len(), 1);
    }

    #[test]
    fn dry_run_does_not_write_state() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        build_tree(root);

        let orchestrator = SequentialPlanOrchestrator::new(config(root), true).unwrap();
        let report = orchestrator.execute("REQ-1", "leaf").unwrap();
        assert!(report.dry_run);
        assert_eq!(report.steps[1].action, "execute");

        let manager = OrchestratorStateManager::with_key(
            OrchestratorStateManager::target_state_path(root, "leaf"),
            vec![b'k'; 32],
        )
        .unwrap();
        assert!(manager.load_and_verify_state().unwrap().is_none());
    }

    #[test]
    fn suspends_when_budget_is_depleted_then_resumes() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        build_tree(root);

        let mut cfg = config(root);
        cfg.policy = TokenBudgetPolicy {
            total_run_budget: 80_000,
            headroom_margin_tokens: 20_000,
            headroom_percent_threshold: 0.15,
            ..TokenBudgetPolicy::default()
        };
        cfg.est_step_tokens = 35_000;

        let orchestrator = SequentialPlanOrchestrator::new(cfg, false).unwrap();
        // root is production-ready (fast-forward, zero tokens), so only leaf
        // spends: 80k - 35k = 45k remaining, which clears every gate.
        let report = orchestrator.execute("REQ-1", "leaf").unwrap();
        assert!(report.is_complete());

        // Tight budget forces suspension before the target step.
        let dir2 = tempfile::tempdir().unwrap();
        let root2 = dir2.path();
        write_plan(root2, ".nb/plan/root", "root", &[], &["leaf"], false);
        write_plan(root2, ".nb/plan/leaf", "leaf", &["root"], &[], false);
        let mut cfg2 = config(root2);
        cfg2.policy = TokenBudgetPolicy {
            total_run_budget: 40_000,
            headroom_margin_tokens: 20_000,
            headroom_percent_threshold: 0.15,
            ..TokenBudgetPolicy::default()
        };
        cfg2.est_step_tokens = 35_000;
        let orchestrator2 = SequentialPlanOrchestrator::new(cfg2, false).unwrap();
        let suspended = match orchestrator2.execute("REQ-2", "leaf") {
            Ok(r) => r,
            Err(e) => panic!("execute failed: {e:?}"),
        };
        assert_eq!(suspended.execution_status, ExecutionStatus::SuspendedTokenBudget);
        assert!(suspended.suspension_reason.is_some());

        // Grant more budget and resume.
        let resumed = orchestrator2.resume("REQ-2", "leaf", 500_000).unwrap();
        assert!(resumed.is_complete());
        assert_eq!(resumed.completed_steps, 1);
    }

    #[test]
    fn unknown_target_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        build_tree(root);
        let orchestrator = SequentialPlanOrchestrator::new(config(root), true).unwrap();
        assert!(orchestrator.validate("nope").is_err());
    }
}
