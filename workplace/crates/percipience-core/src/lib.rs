pub mod ast_pruner;
pub mod contracts;
pub mod diagnostic;
pub mod merkle;
pub mod parity;
pub mod policy;

pub use ast_pruner::{AstPruner, PruningSummary};
pub use contracts::WireContract;
pub use diagnostic::{DiagnosticEngine, DiagnosticReport};
pub use merkle::{MerkleBlock, MerkleLedger};
pub use parity::{ParityEvaluation, PlanParityComparator, PlanParityReport, SemanticParityVectors};
pub use policy::{
    AttentionQuotas, AstPruningPolicy, AstPruningMode, CognitiveRoutingPolicy,
    OperatingMode, PolicyEngine, ProjectPolicy, SelfHealingSla, VcsRepository,
    WireContractRule, ATTENTION_AST_PCT, ATTENTION_CONTRACTS_PCT,
    ATTENTION_HEADROOM_PCT, ATTENTION_MEMORY_PCT, ATTENTION_PERSONA_PCT,
    FLAKY_VARIANCE_THRESHOLD, MAX_HEALING_TURNS, MIN_PARITY_SCORE,
};
