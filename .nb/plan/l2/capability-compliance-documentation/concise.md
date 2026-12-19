---
schema_version: "3.0.0"
plan_type: "layerable_domain_plan"
plan_id: "ext_capability_compliance_documentation"
name: "Percipience Capability Compliance Documentation, Legal Disclaimers & Telemetry Undertakings (Concise Plan)"
parent_master_plan: ".nb/plan/master/parent-master-plan/concise.md"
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

# Percipience Capability Compliance Documentation & Legal Disclaimers (Concise Specification)

## 1. Executive Summary & Scope

The **Percipience Capability Compliance Documentation Plan** (`ext_capability_compliance_documentation`) establishes the authoritative operational, privacy, and legal disclaimer framework for the **Neutron Binary Percipience Context Engineering OS**. Every capability across the Quad-Space runtime, IDE plugins, SaaS onboarding portal, and Enterprise Control Center is paired with:
1. **Specific Operational Disclaimers**: Clear boundary between deterministic platform guardrails and human engineering/review responsibility.
2. **Actionable Operating Instructions**: Clear usage guides for developers, SREs, and tenant administrators.
3. **Privacy & Zero-Source-Egress Statements**: Commitments covering AST metadata-only telemetry, Ed25519 `.nblic` verification, and tenant isolation.
4. **Data Liability Disclaimers & Warranties**: Explicit risk allocation for LLM provider outputs, third-party cloud outages, and self-hosted deployments (UCC § 2-316).
5. **Portal Integration**: Dedicated **Compliance & Docs** surface rendered on both the **SaaS Portal (c)** and **Enterprise Control Center (b)**, backed by `/api/compliance/documentation`.

## 2. Capability Compliance Matrix Summary

| Subsystem / Capability | Audience | Mandatory Notice | Key Protection & Portal Surface |
| :--- | :---: | :---: | :--- |
| **AST Pruning & Token FinOps (`CAP-03`)** | Developer / FinOps | ✅ Yes | Token estimates are telemetry approximations; source code never leaves local workspace. |
| **Merkle DAG Ledger & Sealing** | SRE / Auditor | ✅ Yes | SHA-256 tamper-evidence records metadata hashes only; not a substitute for VCS backups. |
| **Rulesync Policy Projection (`CAP-37`)** | Developer / Admin | ✅ Yes | Enforces `.rulesync/` parity across 15 AI tools; operators must review projected rules. |
| **Swarm & Multi-Model Consensus** | Developer / SRE | ✅ Yes | AI-generated patches require human review and 7-stage gatekeeper verification. |
| **MicroVM Sandbox Execution** | SRE / Security | ✅ Yes | Process/kernel isolation reduces blast radius; no absolute warranty against zero-day host escapes. |
| **OIDC & CBAC Workload Tokens** | Security / Admin | ✅ Yes | Short-lived RS256/CBAC tokens; key rotation and IAM trust boundaries remain tenant responsibility. |
| **Ed25519 `.nblic` Licensing & Seat Quotas** | Tenant Admin | ✅ Yes | Offline asymmetric verification; expired or revoked licenses downgrade gracefully to `plan_free`. |
| **Fleet Heartbeats & Control Center (b)** | Tenant Admin / SRE | ✅ Yes | Latest-snapshot telemetry only (tokens, USD, Merkle commits); zero source code egress. |
| **SaaS Onboarding & Provisioning (c)** | Tenant Admin | ✅ Yes | Self-serve account & `.nblic` minting; customer controls self-hosted Control Center URLs. |
| **IntelliJ & VS Code IDE Plugins (a)** | Developer | ✅ Yes | Bundles local `(a)` variant only; auto-adjusts UI actions to active `.nblic` tier. |
| **7-Stage Pre-Merge Gatekeeper** | Developer / CI | ✅ Yes | Deterministic contract & parity checks; final production merge sign-off remains human-owned. |
| **Cloud-Agnostic Substrate & MySQL/SQLite Store** | SRE / Infra | ✅ Yes | Multi-tenant persistence with tenant scoping; backup & DR cadence owned by operator. |

## 3. Artifacts & Portal Surfaces

1. **Master Markdown Compendium**: `user/outputs/compliance_docs/CAPABILITY_COMPLIANCE_DISCLAIMERS_MASTER.md`
2. **Machine-Readable JSON Catalog**: `user/outputs/compliance_docs/capability_legal_matrix.json`
3. **Rust API Endpoint**: `GET /api/compliance/documentation` (mounted in `saas` and `control-center` modes)
4. **Portal UI Page**: `/compliance-docs` (`data-surface-panel="compliance-docs"`, `data-variant="saas,control-center"`)
