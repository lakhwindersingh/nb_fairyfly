//! End-to-end validation of the materialized plan dependency DAG.
//!
//! These tests read the real `.nb/plan` tree and assert the invariants the
//! `plan dag / resolve / implement` CLI depends on.

use percipience_orchestrator::{PlanDagResolver, StepRole};
use std::path::PathBuf;

fn plan_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .ancestors()
        .nth(3)
        .expect("crate lives three levels below the repo root");
    repo_root.join(".nb/plan")
}

#[test]
fn real_plan_tree_is_a_valid_dag() {
    let root = plan_root();
    let dag = PlanDagResolver::discover(&root)
        .unwrap_or_else(|err| panic!("plan DAG at {} is invalid: {err}", root.display()));

    assert!(dag.len() >= 13, "expected at least 13 plans, got {}", dag.len());
    assert_eq!(
        dag.roots().len(),
        1,
        "the plan DAG must have exactly one root"
    );
    assert!(dag.get("master_parent_framework").is_some());

    // Every plan must be reachable in a topological ordering.
    let order = dag.topological_order().expect("acyclic ordering");
    assert_eq!(order.len(), dag.len());
}

#[test]
fn resolution_puts_predecessors_before_target() {
    let dag = PlanDagResolver::discover(plan_root()).expect("valid plan DAG");
    let chain = dag
        .resolve_chain("domain_saas_portal")
        .expect("saas portal chain");

    let target_index = chain
        .iter()
        .position(|id| id == "domain_saas_portal")
        .expect("target present");
    assert_eq!(
        target_index,
        chain.len() - 1,
        "the requested plan must be last in the chain"
    );

    for required in [
        "master_parent_framework",
        "generic_multitenant_security_mesh",
        "master_enterprise_ui_design_system",
    ] {
        let index = chain
            .iter()
            .position(|id| id == required)
            .unwrap_or_else(|| panic!("missing predecessor {required}"));
        assert!(index < target_index, "{required} must precede the target");
    }

    let steps = dag.resolve_steps("domain_saas_portal").expect("steps");
    assert_eq!(steps.last().unwrap().role, StepRole::Target);
    assert!(steps[..steps.len() - 1]
        .iter()
        .all(|step| step.role == StepRole::Predecessor));
}

#[test]
fn pending_target_resolves_its_chain() {
    let dag = PlanDagResolver::discover(plan_root()).expect("valid plan DAG");
    let node = dag
        .get("master_sequential_plan_orchestrator")
        .expect("orchestrator plan present");

    // The plan is declared `planned` / `production_ready: false`.
    assert!(!node.implemented);
    let pending = dag
        .pending_steps("master_sequential_plan_orchestrator")
        .expect("pending steps");
    assert!(
        pending
            .iter()
            .any(|step| step.plan_id == "master_sequential_plan_orchestrator"),
        "the unimplemented target must be scheduled"
    );
}

#[test]
fn unknown_plan_is_rejected() {
    let dag = PlanDagResolver::discover(plan_root()).expect("valid plan DAG");
    let err = dag.resolve_chain("does_not_exist").unwrap_err().to_string();
    assert!(err.contains("PLAN_DAG_UNKNOWN_PLAN"), "unexpected error: {err}");
}
