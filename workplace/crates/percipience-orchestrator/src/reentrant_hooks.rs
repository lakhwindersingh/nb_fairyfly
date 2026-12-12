//! Re-entrant hook lifecycle for sequential plan execution.
//!
//! Implements the 7-stage lifecycle from §4 of
//! `master_sequential_plan_orchestrator`. The pipeline is deliberately
//! deterministic: every stage returns a decision, and the trace is persisted
//! alongside the step so a resumed run can explain exactly where it stopped.

use crate::orchestrator_state::OrchestratorState;
use crate::token_budget::{HeadroomReport, TokenBudgetEngine};
use serde::{Deserialize, Serialize};

/// The ordered stages of a single plan step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum HookStage {
    /// Resume check: compare against authenticated completed steps.
    PreStep,
    /// Differential fingerprint and skippability decision.
    ResumeCheck,
    /// Contract assertion and worktree provisioning.
    Spawn,
    /// Bounded TDD execution.
    StepExecution,
    /// HMAC handover token.
    Handoff,
    /// Six-vector parity gate.
    VerificationGate,
    /// Merkle block append and recovery-point snapshot.
    Sealing,
    /// Graceful suspension on budget exhaustion or manual stop.
    Suspend,
    /// Zero-token re-entry.
    Resume,
}

/// What the orchestrator should do with a step.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum StepDisposition {
    /// The step is already complete and authenticated; burn zero tokens.
    FastForward { recovery_point: String },
    /// Execute the step against the remaining budget.
    Execute,
    /// Stop before starting the step.
    Suspend { budget: HeadroomReport },
}

/// Records the stages traversed for one step.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HookTrace {
    pub plan_id: String,
    pub stages: Vec<HookStage>,
}

impl HookTrace {
    pub fn new(plan_id: impl Into<String>) -> Self {
        Self {
            plan_id: plan_id.into(),
            stages: Vec::new(),
        }
    }

    pub fn enter(&mut self, stage: HookStage) -> &mut Self {
        self.stages.push(stage);
        self
    }

    pub fn reached(&self, stage: HookStage) -> bool {
        self.stages.contains(&stage)
    }
}

/// The re-entrant pre-step decision.
///
/// Order is fixed: authenticated completion wins over budget, because a
/// fast-forward costs no tokens. Only a step that will actually execute needs
/// headroom.
pub fn pre_step_disposition(
    plan_id: &str,
    completed_recovery_points: &std::collections::BTreeMap<String, String>,
    budget: &TokenBudgetEngine,
    est_step_tokens: u64,
) -> StepDisposition {
    if let Some(recovery_point) = completed_recovery_points.get(plan_id) {
        return StepDisposition::FastForward {
            recovery_point: recovery_point.clone(),
        };
    }

    let report = budget.check_headroom(est_step_tokens);
    if report.healthy {
        StepDisposition::Execute
    } else {
        StepDisposition::Suspend { budget: report }
    }
}

/// Return the completed `plan_id -> recovery_point` map from a verified state.
pub fn completed_recovery_points(state: Option<&OrchestratorState>) -> std::collections::BTreeMap<String, String> {
    state
        .map(|state| {
            state
                .completed_steps
                .iter()
                .map(|step| (step.plan_id.clone(), step.recovery_point.clone()))
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::token_budget::TokenBudgetPolicy;
    use std::collections::BTreeMap;

    #[test]
    fn completed_step_fast_forwards_without_budget() {
        let mut budget = TokenBudgetEngine::new(TokenBudgetPolicy::with_total_budget(100_000));
        budget.record_usage("a", 95_000, 0, 0);
        let mut completed = BTreeMap::new();
        completed.insert("a".to_string(), "RP_a".to_string());

        match pre_step_disposition("a", &completed, &budget, 35_000) {
            StepDisposition::FastForward { recovery_point } => assert_eq!(recovery_point, "RP_a"),
            other => panic!("expected fast-forward, got {other:?}"),
        }
    }

    #[test]
    fn incomplete_step_executes_when_budget_is_healthy() {
        let budget = TokenBudgetEngine::new(TokenBudgetPolicy::default());
        let completed = BTreeMap::new();
        assert_eq!(
            pre_step_disposition("b", &completed, &budget, 35_000),
            StepDisposition::Execute
        );
    }

    #[test]
    fn incomplete_step_suspends_when_budget_is_depleted() {
        let mut budget = TokenBudgetEngine::new(TokenBudgetPolicy::with_total_budget(100_000));
        budget.record_usage("a", 90_000, 0, 0);
        let completed = BTreeMap::new();
        match pre_step_disposition("b", &completed, &budget, 35_000) {
            StepDisposition::Suspend { budget } => assert!(!budget.healthy),
            other => panic!("expected suspend, got {other:?}"),
        }
    }

    #[test]
    fn trace_records_stage_order() {
        let mut trace = HookTrace::new("p");
        trace.enter(HookStage::PreStep);
        trace.enter(HookStage::ResumeCheck);
        trace.enter(HookStage::Sealing);
        assert_eq!(trace.stages, vec![HookStage::PreStep, HookStage::ResumeCheck, HookStage::Sealing]);
        assert!(trace.reached(HookStage::Sealing));
        assert!(!trace.reached(HookStage::Suspend));
    }
}
