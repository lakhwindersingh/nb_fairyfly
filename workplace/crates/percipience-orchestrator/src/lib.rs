pub mod agent_manifest;
pub mod bootstrap;
pub mod dag;
pub mod finops_reconciler;
pub mod hooks;
pub mod plan_dag;
pub mod registry_sync;
pub mod rulesync_projection;
pub mod submodule_orchestrator;
pub mod workflow_state;

pub use agent_manifest::{AgentManifest, AgentSpec};
pub use bootstrap::{BootstrapOrchestrator, BootstrapPhaseResult, BootstrapReport, BootstrapSequence};
pub use dag::{DagScheduler, PlanNode};
pub use finops_reconciler::{FinOpsReconciliationReport, FinOpsReconciler};
pub use hooks::{LifecycleHookManager, LifecycleStage};
pub use plan_dag::{
    PlanDag, PlanDagBlock, PlanDagLedger, PlanDagNode, PlanDagResolver, PlanEdge, PlanStep,
    PlanSurface, StepRole, ERR_PLAN_DAG_INVALID, ERR_PLAN_DAG_UNIMPLEMENTED_PREDECESSOR,
    ERR_PLAN_DAG_UNKNOWN_PLAN,
};
pub use registry_sync::{RegistryProjection, RegistrySynchronizer};
pub use rulesync_projection::{
    Projection, ProjectionKind, ProjectionStatus, RulesyncDoctorReport, RulesyncProjector,
    RulesyncReport, RulesyncTargetSpec, ERR_RULESYNC_PROJECTION_DRIFT, ERR_RULESYNC_UNAVAILABLE,
    RULESYNC_FEATURES, RULESYNC_SOURCE_DIR, RULESYNC_TARGETS,
};
pub use submodule_orchestrator::{OrchestratorLedgerState, SubmoduleOrchestrator, SubmoduleState};
pub use workflow_state::{StepExecution, WorkflowRun, WorkflowStateLedger};
