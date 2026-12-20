---
schema_version: "3.0.0"
plan_type: "layerable_domain_plan"
plan_id: "ext_capability_regression_suite"
name: "Percipience Comprehensive Capability Regression Test Suite (Concise Plan)"
parent_master_plan: ".nb/plan/master/parent-master-plan/concise.md"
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

# Percipience Comprehensive Capability Regression Test Suite (Concise Specification)

## 1. Objective

Establish a deterministic, 100%-traceable regression test suite covering all **52** capabilities (`CAP-01`..`CAP-52`) defined in `workplace/portal/content/capabilities.json` across the pure-Rust workspace (`percipience-core`, `percipience-security`, `percipience-orchestrator`, `percipience-fleet`, `percipience-packager`, `percipience-server`, `percipience-lsp`, `percipience-cli`) and Python verification gates.

## 2. Capability Domain Coverage

| Domain Group | Mapped CAP IDs | Primary Crate / Surface |
| :--- | :--- | :--- |
| **Context, Ingestion & Logs** | `CAP-01,10,20,26,35` | `percipience-core`, `percipience-orchestrator` |
| **AST Pruning & Token FinOps** | `CAP-03,04,18,24,25,33` | `percipience-core`, `percipience-orchestrator`, `percipience-fleet` |
| **Security, Guardrails & PII** | `CAP-02,14,32,38,39,45` | `percipience-security`, `percipience-packager`, `percipience-server` |
| **Cryptographic Merkle & WORM** | `CAP-08,11,23` | `percipience-core`, `percipience-server` |
| **Verification, Parity & Docs** | `CAP-06,21,30,37` | `percipience-core`, `percipience-orchestrator`, `percipience-server` |
| **Concurrency, Leases & DEWS** | `CAP-05,22,48,49,50` | `percipience-fleet`, `percipience-cli` |
| **Resilience, CI/CD & Recovery** | `CAP-07,16,28,29` | `percipience-core`, `percipience-orchestrator` |
| **Governance & Swarm Consensus** | `CAP-09,17,31,47,51,52` | `percipience-security`, `percipience-orchestrator` |
| **Observability & Evals** | `CAP-19,34,37` | `percipience-fleet`, `percipience-server`, `percipience-orchestrator` |
| **Enterprise Fleet & Multi-Tenant** | `CAP-40,41,42,43,44` | `percipience-core`, `percipience-fleet`, `percipience-server` |
| **Platform, Packaging & IDE DX** | `CAP-12,13,15,27,36,46` | `percipience-packager`, `percipience-server`, `percipience-lsp`, `percipience-cli` |

## 3. Deliverables

1. **Rust Integration Suite**: `workplace/crates/percipience-cli/tests/test_capability_regression_suite.rs` with 52 explicit `cap_01_*`..`cap_52_*` test functions + catalog completeness check.
2. **Python Traceability Gate**: `workplace/tests/test_capability_regression_matrix.py` verifying 1:1 parity between `capabilities.json`, `capability_legal_matrix.json`, and Rust regression tests.
3. **Regression Test Report**: `workplace/docs/reports/capability_regression_test_report.md` recording exact observed pass/fail counts across all suites and gatekeeper stages.
