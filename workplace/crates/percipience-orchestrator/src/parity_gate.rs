//! Six-vector semantic parity gate for sequential plan increments.
//!
//! Enforces §2.1 of `master_sequential_plan_orchestrator`:
//!
//! ```text
//! S_SP = 0.20*S_AST + 0.25*S_Contract + 0.20*S_Behavior
//!      + 0.15*S_Handover + 0.10*S_Doc + 0.10*S_SupplyChain
//! Gate = (S_SP >= 0.95) AND (S_Contract == 1.00) AND (S_SupplyChain == 1.00)
//! ```

use anyhow::{bail, Result};
use percipience_core::{ParityEvaluation, SemanticParityVectors};

/// Error emitted when an increment fails the parity gate.
pub const ERR_PARITY_GATE_FAILED: &str = "SEMANTIC_PARITY_GATE_FAILED";

/// Hard threshold for the composite score.
pub const PARITY_THRESHOLD: f64 = 0.950;

/// Thin governance wrapper over the core parity evaluator.
pub struct ParityGate;

impl ParityGate {
    /// Score the vectors without enforcing the gate.
    pub fn evaluate(vectors: SemanticParityVectors) -> ParityEvaluation {
        ParityEvaluation::evaluate(vectors)
    }

    /// Score the vectors and fail closed when the gate does not pass.
    pub fn enforce(vectors: SemanticParityVectors) -> Result<ParityEvaluation> {
        let evaluation = Self::evaluate(vectors);
        if evaluation.gate_status != "PASSED" {
            bail!(
                "{ERR_PARITY_GATE_FAILED}: composite {:.3} (threshold {:.3}), contract {:.3}, supply-chain {:.3}",
                evaluation.composite_score,
                PARITY_THRESHOLD,
                evaluation.vectors.contract_parity,
                evaluation.vectors.supply_chain_parity,
            );
        }
        Ok(evaluation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_vectors_pass() {
        let evaluation = ParityGate::enforce(SemanticParityVectors::default()).unwrap();
        assert_eq!(evaluation.gate_status, "PASSED");
        assert!(evaluation.composite_score >= PARITY_THRESHOLD);
    }

    #[test]
    fn contract_breach_fails_even_with_high_composite() {
        let vectors = SemanticParityVectors {
            contract_parity: 0.99,
            ..SemanticParityVectors::default()
        };
        let err = ParityGate::enforce(vectors).unwrap_err().to_string();
        assert!(err.contains(ERR_PARITY_GATE_FAILED));
    }

    #[test]
    fn supply_chain_breach_fails() {
        let vectors = SemanticParityVectors {
            supply_chain_parity: 0.98,
            ..SemanticParityVectors::default()
        };
        let err = ParityGate::enforce(vectors).unwrap_err().to_string();
        assert!(err.contains(ERR_PARITY_GATE_FAILED));
    }

    #[test]
    fn low_composite_fails() {
        let vectors = SemanticParityVectors {
            ast_parity: 0.5,
            behavior_parity: 0.5,
            ..SemanticParityVectors::default()
        };
        assert!(ParityGate::enforce(vectors).is_err());
    }
}
