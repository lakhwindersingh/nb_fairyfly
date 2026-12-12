//! Token budget accounting and deterministic headroom suspension.
//!
//! Implements §5 of `master_sequential_plan_orchestrator`: a sliding token
//! budget across plans and phases that triggers a graceful suspension before
//! a step can overrun the remaining allowance.
//!
//! The engine is pure accounting — it never calls a model. Executors report
//! usage through [`TokenBudgetEngine::record_usage`]; the orchestrator asks
//! [`TokenBudgetEngine::check_headroom`] before every step.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Governance parameters for a sequential plan run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenBudgetPolicy {
    /// Whole-run budget in tokens.
    pub total_run_budget: u64,
    /// Soft cap applied to a single plan.
    pub plan_budget_cap: u64,
    /// Absolute headroom reserved before suspension is triggered.
    pub headroom_margin_tokens: u64,
    /// Fractional headroom reserved before suspension is triggered (0.0..=1.0).
    pub headroom_percent_threshold: f64,
}

impl Default for TokenBudgetPolicy {
    fn default() -> Self {
        Self {
            total_run_budget: 1_000_000,
            plan_budget_cap: 150_000,
            headroom_margin_tokens: 20_000,
            headroom_percent_threshold: 0.15,
        }
    }
}

impl TokenBudgetPolicy {
    /// Build a policy for an explicit run budget, keeping the default caps.
    pub fn with_total_budget(total_run_budget: u64) -> Self {
        Self {
            total_run_budget,
            ..Self::default()
        }
    }
}

/// Outcome of a headroom check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeadroomReport {
    /// `true` when the next step may proceed.
    pub healthy: bool,
    /// Tokens left in the run budget.
    pub remaining: u64,
    /// Remaining budget as a fraction of the total (0.0..=1.0).
    pub percent_remaining: f64,
    /// Human-readable justification, suitable for suspension messages.
    pub reason: String,
}

impl HeadroomReport {
    pub fn is_healthy(&self) -> bool {
        self.healthy
    }
}

/// Tracks spend against a [`TokenBudgetPolicy`].
#[derive(Debug, Clone)]
pub struct TokenBudgetEngine {
    policy: TokenBudgetPolicy,
    total_spent: u64,
    plan_spent: BTreeMap<String, u64>,
}

impl TokenBudgetEngine {
    pub fn new(policy: TokenBudgetPolicy) -> Self {
        Self {
            policy,
            total_spent: 0,
            plan_spent: BTreeMap::new(),
        }
    }

    /// Rehydrate an engine from an authenticated snapshot (resume path).
    pub fn with_spent(policy: TokenBudgetPolicy, total_spent: u64, plan_spent: BTreeMap<String, u64>) -> Self {
        Self {
            policy,
            total_spent,
            plan_spent,
        }
    }

    pub fn policy(&self) -> &TokenBudgetPolicy {
        &self.policy
    }

    pub fn total_spent(&self) -> u64 {
        self.total_spent
    }

    pub fn remaining(&self) -> u64 {
        self.policy.total_run_budget.saturating_sub(self.total_spent)
    }

    pub fn plan_spent(&self, plan_id: &str) -> u64 {
        self.plan_spent.get(plan_id).copied().unwrap_or(0)
    }

    pub fn per_plan_usage(&self) -> &BTreeMap<String, u64> {
        &self.plan_spent
    }

    /// Record usage reported by an executor. Returns the accounted delta.
    pub fn record_usage(
        &mut self,
        plan_id: &str,
        prompt_tokens: u64,
        completion_tokens: u64,
        reasoning_tokens: u64,
    ) -> u64 {
        let delta = prompt_tokens
            .saturating_add(completion_tokens)
            .saturating_add(reasoning_tokens);
        self.total_spent = self.total_spent.saturating_add(delta);
        let entry = self.plan_spent.entry(plan_id.to_string()).or_insert(0);
        *entry = entry.saturating_add(delta);
        delta
    }

    /// Grant additional budget on resume without resetting prior spend.
    pub fn grant_budget(&mut self, additional: u64) {
        self.policy.total_run_budget = self.policy.total_run_budget.saturating_add(additional);
    }

    /// Check whether the next step may proceed.
    ///
    /// Three independent conditions trigger suspension, evaluated in order:
    /// absolute headroom, fractional headroom, and step estimate.
    pub fn check_headroom(&self, est_next_step_tokens: u64) -> HeadroomReport {
        let remaining = self.remaining();
        let percent_remaining = if self.policy.total_run_budget == 0 {
            0.0
        } else {
            remaining as f64 / self.policy.total_run_budget as f64
        };

        if remaining <= self.policy.headroom_margin_tokens {
            return HeadroomReport {
                healthy: false,
                remaining,
                percent_remaining,
                reason: format!(
                    "headroom depleted: {remaining} tokens remaining (<= absolute margin {})",
                    self.policy.headroom_margin_tokens
                ),
            };
        }

        if percent_remaining <= self.policy.headroom_percent_threshold {
            return HeadroomReport {
                healthy: false,
                remaining,
                percent_remaining,
                reason: format!(
                    "headroom depleted: {:.1}% budget remaining (<= {:.1}% threshold)",
                    percent_remaining * 100.0,
                    self.policy.headroom_percent_threshold * 100.0
                ),
            };
        }

        if remaining < est_next_step_tokens {
            return HeadroomReport {
                healthy: false,
                remaining,
                percent_remaining,
                reason: format!(
                    "insufficient tokens for next step: {remaining} remaining vs {est_next_step_tokens} estimated"
                ),
            };
        }

        HeadroomReport {
            healthy: true,
            remaining,
            percent_remaining,
            reason: format!(
                "budget healthy: {remaining} tokens remaining ({:.1}%)",
                percent_remaining * 100.0
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_usage_across_plans() {
        let mut engine = TokenBudgetEngine::new(TokenBudgetPolicy::default());
        assert_eq!(engine.record_usage("a", 100, 200, 50), 350);
        assert_eq!(engine.record_usage("a", 10, 10, 0), 20);
        assert_eq!(engine.record_usage("b", 1, 1, 1), 3);
        assert_eq!(engine.total_spent(), 373);
        assert_eq!(engine.plan_spent("a"), 370);
        assert_eq!(engine.plan_spent("b"), 3);
    }

    #[test]
    fn suspends_on_absolute_margin() {
        let policy = TokenBudgetPolicy {
            total_run_budget: 100_000,
            headroom_margin_tokens: 20_000,
            ..TokenBudgetPolicy::default()
        };
        let mut engine = TokenBudgetEngine::new(policy);
        engine.record_usage("a", 80_500, 0, 0);
        let report = engine.check_headroom(1_000);
        assert!(!report.healthy);
        assert!(report.reason.contains("absolute margin"));
    }

    #[test]
    fn suspends_on_percent_threshold() {
        let policy = TokenBudgetPolicy {
            total_run_budget: 1_000_000,
            headroom_margin_tokens: 20_000,
            headroom_percent_threshold: 0.15,
            ..TokenBudgetPolicy::default()
        };
        let mut engine = TokenBudgetEngine::new(policy);
        engine.record_usage("a", 860_000, 0, 0);
        let report = engine.check_headroom(10_000);
        assert!(!report.healthy);
        assert!(report.reason.contains("budget remaining"));
    }

    #[test]
    fn suspends_on_step_estimate() {
        let policy = TokenBudgetPolicy {
            total_run_budget: 1_000_000,
            headroom_percent_threshold: 0.10,
            ..TokenBudgetPolicy::default()
        };
        let mut engine = TokenBudgetEngine::new(policy);
        engine.record_usage("a", 820_000, 0, 0);
        // 180k left: above the 20k margin and above 10%, but below the 200k estimate.
        let report = engine.check_headroom(200_000);
        assert!(!report.healthy);
        assert!(report.reason.contains("insufficient tokens"));
    }

    #[test]
    fn healthy_when_budget_is_ample() {
        let engine = TokenBudgetEngine::new(TokenBudgetPolicy::default());
        let report = engine.check_headroom(35_000);
        assert!(report.healthy);
        assert_eq!(report.remaining, 1_000_000);
        assert!((report.percent_remaining - 1.0).abs() < 1e-9);
    }

    #[test]
    fn granting_budget_reopens_headroom() {
        let policy = TokenBudgetPolicy::with_total_budget(100_000);
        let mut engine = TokenBudgetEngine::new(policy);
        engine.record_usage("a", 90_000, 0, 0);
        assert!(!engine.check_headroom(5_000).healthy);
        engine.grant_budget(500_000);
        assert!(engine.check_headroom(5_000).healthy);
    }
}
