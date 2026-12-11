use crate::rulesync_projection::{RulesyncProjector, RulesyncReport};
use anyhow::Result;
use percipience_core::{MerkleLedger, ParityEvaluation, SemanticParityVectors};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LifecycleStage {
    PreSpawn,
    PreExecution,
    InFlightGuardrail,
    Handover,
    /// Mandatory CAP-37 projection after every heavy task.
    PostExecution,
    /// Mandatory CAP-37 projection after context compression and before the
    /// Merkle seal.
    PostCompression,
    PreMergeGate,
    PostFailure,
    PostMergeSeal,
}

pub struct LifecycleHookManager;

impl LifecycleHookManager {
    pub fn execute_pre_merge_gate(vectors: SemanticParityVectors) -> Result<ParityEvaluation> {
        let eval = ParityEvaluation::evaluate(vectors);
        if eval.gate_status != "PASSED" {
            anyhow::bail!("Pre-Merge Gatekeeper failed: composite score {} < 0.950", eval.composite_score);
        }
        Ok(eval)
    }

    /// CAP-37 `post_execution` hook: republish the agent rule projection after
    /// any heavy task so the next agent starts from current policy.
    pub fn execute_post_execution(repo_root: &Path) -> Result<RulesyncReport> {
        RulesyncProjector::post_execution(repo_root)
    }

    /// CAP-37 `post_compression` hook: compression rewrites the canonical rule
    /// projection, so it must be republished here — strictly before the seal.
    pub fn execute_post_compression(repo_root: &Path) -> Result<RulesyncReport> {
        RulesyncProjector::post_compression(repo_root)
    }

    /// CAP-37 drift gate used by the 7-stage gatekeeper. Fails with
    /// `RULESYNC_PROJECTION_DRIFT` when any generated artifact is stale.
    pub fn execute_rulesync_gate(repo_root: &Path) -> Result<RulesyncReport> {
        RulesyncProjector::enforce_seal_gate(repo_root)
    }

    pub fn execute_post_merge_seal(ledger: &mut MerkleLedger, block_id: &str, git_sha: &str) -> Result<String> {
        let block = ledger.append(
            block_id,
            "SEALED_MERKLE_ROOT",
            git_sha,
            serde_json::json!({ "event": "post_merge_seal", "status": "immutable" }),
        )?;
        Ok(block.block_hash.clone())
    }

    /// Ordering-enforced seal: the mandatory rulesync drift gate runs first, so
    /// a drifted projection can never be sealed into the Merkle DAG.
    pub fn execute_post_merge_seal_guarded(
        ledger: &mut MerkleLedger,
        repo_root: &Path,
        block_id: &str,
        git_sha: &str,
    ) -> Result<String> {
        Self::execute_rulesync_gate(repo_root)?;
        Self::execute_post_merge_seal(ledger, block_id, git_sha)
    }
}
