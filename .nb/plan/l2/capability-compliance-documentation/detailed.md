---
schema_version: "3.0.0"
plan_type: "layerable_domain_plan"
plan_id: "ext_capability_compliance_documentation"
name: "Percipience Capability Compliance Documentation, Legal Disclaimers & Telemetry Undertakings (Detailed Plan)"
parent_master_plan: ".nb/plan/master/parent-master-plan/detailed.md"
maturity:
  stage: IMPLEMENTATION_READY
  implementation_status: structured_specification
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.988
  gate_status: PASSED
  vectors:
    ast_parity: 0.99
    contract_parity: 0.98
    behavior_parity: 0.99
    handover_parity: 0.98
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
  layer: 3
  predecessors:
  - plan_id: domain_saas_portal
  - plan_id: master_parent_framework
  successors: []
  emits:
    capabilities: [comprehensive_developer_sre_tenant_admin_operating_instructions, data_liability_disclaimers_software_as_is_warranties, limited_liability_undertakings_autonomous_agent_assumption_of_risk, saas_portal_enterprise_control_center_compliance_documentation_surface, soc2_gdpr_zero_source_egress_cryptographic_telemetry_privacy_statements, tailored_operational_disclaimers_for_all_core_percipience_subsystems]
    specs: []
---

# Percipience Capability Compliance Documentation & Legal Disclaimers (Detailed Specification)

## 1. Architectural Objectives

Percipience operates across three distinct deployment surfaces:
- **(a) Local Workspace Node**: Developer workstation daemon & IDE plugins (IntelliJ/PyCharm, VS Code) performing AST pruning, Merkle sealing, rulesync projection, and outbound heartbeat emission.
- **(b) Enterprise Control Center**: Tenant-isolated fleet command center ingesting latest-snapshot heartbeats (`tokens_saved`, `gross_savings_usd`, `merkle_commits`), compliance snapshots, and pull-based signed commands.
- **(c) SaaS Internet-Facing Portal**: Onboarding, capability showcase, tenant account creation, and Ed25519 `.nblic` license minting.

This plan ensures every capability is documented with:
1. **Operational Scope & Limitations**
2. **Step-by-Step Operator Instructions**
3. **Data Privacy & Telemetry Boundary Undertakings**
4. **Warranty & Liability Disclaimers**

## 2. Telemetry & Zero-Source-Egress Undertakings

- **No Source Code Egress**: Local nodes transmit only node identifiers (`node_id`, `hostname`), `tenant_id`, `license_id`, `active_worktrees`, `total_tokens_saved`, `total_gross_savings_usd`, and `merkle_commits`. Proprietary source files, prompts, and secrets remain strictly inside the local workspace.
- **Latest-Snapshot Semantics**: Control Center fleet ingestion replaces node metrics per heartbeat rather than summing across health checks, guaranteeing accurate FinOps reporting without double counting.
- **Asymmetric License Verification**: Ed25519 `.nblic` licenses allow local nodes and self-hosted Control Centers to verify tenant entitlements using only the public key without sharing SaaS signing secrets.

## 3. Dual-Surface Portal Exposure

- **SaaS Portal (c)**: Prospective and onboarding tenants inspect full capability disclaimers, privacy commitments, and tier terms before minting a `.nblic` license.
- **Enterprise Control Center (b)**: Tenant administrators and compliance auditors inspect live-linked capability undertakings, telemetry boundaries, and audit guidance directly beside fleet node metrics.
- **Local Workspace (a)**: Excluded from `(b)` and `(c)` portal bundles (`data-variant="saas,control-center"`), keeping IDE and local node footprints minimal.
