---
schema_version: "3.0.0"
plan_type: "layerable_domain_plan"
plan_id: "ext_capability_regression_suite"
name: "Percipience Comprehensive Capability Regression Test Suite (Detailed Plan)"
parent_master_plan: ".nb/plan/master/parent-master-plan/detailed.md"
maturity:
  stage: COMPLETED
  implementation_status: production_runtime
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.99
  gate_status: PASSED
  vectors:
    ast_parity: 0.99
    contract_parity: 0.99
    behavior_parity: 0.99
    handover_parity: 0.99
    doc_parity: 0.99
    supply_chain_parity: 0.99
autonomous_execution:
  orchestrator_agent: agent_sequential_plan_orchestrator
  execution_engine: dynamic_dag
  worktree_isolation: true
  max_healing_loops: 3
  handoff_protocol: hmac_sha256_attested
  anti_drift_gate: true
plan_dag:
  layer: 4
  predecessors:
  - plan_id: domain_saas_portal
  - plan_id: ext_capability_compliance_documentation
  - plan_id: master_parent_framework
  successors: []
  emits:
    capabilities: [100_traceable_regression_tests_for_cap_01_through_cap_52, CAP-01, CAP-52, automated_capability_regression_test_report, cross_crate_rust_integration_verification, python_catalog_to_test_completeness_gate]
    specs: []
---

# Percipience Comprehensive Capability Regression Test Suite (Detailed Specification)

## 1. Architecture & Test Pyramid Integration

This plan extends `percipience_master_test_plan` by adding a deterministic, capability-indexed regression layer that maps every capability (`cap_01`..`cap_52`) in `workplace/portal/content/capabilities.json` to an executable Rust test case in `workplace/crates/percipience-cli/tests/test_capability_regression_suite.rs`.

## 2. Verification Invariants

1. **Zero Unmapped Capabilities**: `cap_00_catalog_completeness` and `workplace/tests/test_capability_regression_matrix.py` fail immediately if any `cap_XX` entry in `capabilities.json` lacks a corresponding `cap_XX_*` test or compliance mapping.
2. **Real Engine Execution**: Every test invokes the actual workspace crate APIs (`AstPruner`, `MerkleLedger`, `PolicyEngine`, `SemanticParityGate`, `DiagnosticSelfRepair`, `PiiSanitizer`, `AuthGate`, `PromptFirewall`, `HandoffToken`, `PlanDag`, `TokenBudget`, `FleetAggregator`, `WorktreeLeaseManager`, `Packager`, `percipience_server::build_router`, `percipience_lsp`).
3. **Tri-Variant & Security Isolation**: Verifies `local` route exclusion, `control-center` tenant/JWT isolation and non-double-counting heartbeat snapshots, and `saas` Stripe/account/Ed25519 `.nblic` minting.
4. **Report Traceability**: `workplace/docs/reports/capability_regression_test_report.md` captures exact command outputs, pass counts, and Merkle seal block.
