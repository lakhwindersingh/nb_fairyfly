---
schema_version: "3.0.0"
plan_type: "layerable_domain_plan"
plan_id: "ext_capability_compliance_documentation"
name: "Percipience Capability Compliance Documentation, Legal Disclaimers & Telemetry Undertakings (Concise Plan)"
parent_master_plan: ".nb/plan/master/parent-master-plan/concise.md"
maturity:
  stage: COMPLETED
  implementation_status: production_runtime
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
  successors: [ext_capability_regression_suite]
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
5. **Portal Integration**: Dedicated **Compliance & Docs** surface rendered on both the **SaaS Portal (c)** and **Enterprise Control Center (b)**, backed by `GET /api/compliance/documentation` (JSON) and `GET /api/compliance/documentation/markdown` (Markdown download), plus affirmative compliance acceptance recorded on `SaasAccount` during `/onboarding`.

## 2. Capability Compliance Matrix Summary

All **52** capabilities (`CAP-01`..`CAP-52`) in `workplace/portal/content/capabilities.json` are mapped via `cap_ids` into **12** deterministic compliance subsystems:

| Subsystem / Capability | Mapped CAP IDs | Audience | Key Protection & Portal Surface |
| :--- | :--- | :---: | :--- |
| **AST Pruning & Token FinOps** | `CAP-03,18,24,25,30,33` | Developer / FinOps | Token estimates are telemetry approximations; source code never leaves local workspace. |
| **Merkle DAG Ledger & Sealing** | `CAP-02,08,10,11,23` | SRE / Auditor | SHA-256 tamper-evidence records metadata hashes only; not a substitute for VCS backups. |
| **Rulesync & Living Docs** | `CAP-01,12,20,21,27,37` | Developer / Admin | Enforces `.rulesync/` parity across 15 AI tools; operators must review projected rules. |
| **Swarm & Multi-Model Consensus** | `CAP-04,09,17,28,31,34,35,47,51,52` | Developer / SRE | AI-generated patches require human review and 7-stage gatekeeper verification. |
| **Worktree & Containerized Runner** | `CAP-05,48,49,50` | SRE / Security | Ephemeral worktree/container isolation reduces blast radius; no host zero-day warranty. |
| **PII Vault, Firewall & Tenant Auth** | `CAP-38,39,40` | Security / Admin | JWT/CBAC tokens & PII redaction; IAM scoping and key rotation remain tenant responsibility. |
| **Ed25519 `.nblic` Licensing** | `CAP-14,36` | Tenant Admin | Offline asymmetric verification; expired or revoked licenses downgrade to `plan_free`. |
| **Fleet Heartbeats & Control Center (b)** | `CAP-19,41,42,43,44,45` | Tenant Admin / SRE | Latest-snapshot telemetry (`tokens_saved`, `usd`, `merkle_commits`, compliance); zero source egress. |
| **SaaS Onboarding & Provisioning (c)** | `CAP-13,15` | Tenant Admin | Self-serve account & `.nblic` minting with recorded `accepted_compliance_version` & timestamp. |
| **IntelliJ & VS Code IDE Plugins (a)** | `CAP-46` | Developer | Bundles local `(a)` variant only; auto-adjusts UI actions to active `.nblic` tier. |
| **7-Stage Pre-Merge Gatekeeper** | `CAP-06,07,16,26,29,32` | Developer / CI | Deterministic contract & parity checks; final production merge sign-off remains human-owned. |
| **Cloud-Agnostic Substrate & Store** | `CAP-22` | SRE / Infra | Multi-tenant persistence with tenant scoping; backup & DR cadence owned by operator. |

## 3. Artifacts & Portal Surfaces

1. **Master Markdown Compendium**: `workplace/portal/content/CAPABILITY_COMPLIANCE_DISCLAIMERS_MASTER.md` (synced to `user/outputs/compliance_docs/CAPABILITY_COMPLIANCE_DISCLAIMERS_MASTER.md`)
2. **Machine-Readable JSON Catalog**: `workplace/portal/content/capability_legal_matrix.json` (synced to `user/outputs/compliance_docs/capability_legal_matrix.json`)
3. **Rust API Endpoints**: `GET /api/compliance/documentation` & `GET /api/compliance/documentation/markdown` (mounted in `saas` and `control-center` modes, excluded from `local`)
4. **Portal UI Page**: `/compliance-docs` (`data-surface-panel="compliance-docs"`, `data-variant="saas,control-center"`) + `/onboarding` compliance acceptance checkbox (`accepted_compliance_version: "1.0.0"`)
