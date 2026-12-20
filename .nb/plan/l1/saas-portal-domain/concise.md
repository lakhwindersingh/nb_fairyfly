---
plan_type: "layerable_domain_plan"
plan_id: "domain_saas_portal"
name: "Enterprise SaaS, Corporate Portals & Web Platform Ecosystem"
parent_master_plan: "master/parent-master-plan/concise.md"
tier_mapping:
  tier_2: "Enterprise Domain Rules & Wire Contracts (.nb/context/contracts/, .nb/context/rules/)"
  tier_3: "Specialist Subagents & Delivery Workflows (.nb/agentic/custom/agents/, .nb/agentic/custom/workflows/)"
model_tiering_policy:
  provider_agnostic: true
  tier_a_model: "claude-3-7-sonnet / pro"
  tier_b_model: "claude-3-5-haiku / flash"
maturity:
  stage: COMPLETED
  implementation_status: production_runtime
  test_coverage: 100
  production_ready: true
semantic_parity:
  composite_score: 0.985
  gate_status: PASSED
  vectors:
    ast_parity: 0.99
    contract_parity: 0.98
    behavior_parity: 0.99
    handover_parity: 0.98
    doc_parity: 0.98
    supply_chain_parity: 0.99
autonomous_execution:
  orchestrator_agent: agent_sequential_plan_orchestrator
  execution_engine: dynamic_dag
  worktree_isolation: true
  max_healing_loops: 3
  handoff_protocol: hmac_sha256_attested
  anti_drift_gate: true
plan_dag:
  layer: 2
  predecessors:
  - plan_id: generic_multitenant_security_mesh
    consumes:
      capabilities: [multi_tenant_rbac, adaptive_authentication, zero_trust_mfa, pii_protection, tenant_isolation]
      specs: [.nb/context/contracts/security_mesh_wire_contract.yaml, .nb/context/contracts/auth_telemetry_schema.json]
  - plan_id: master_enterprise_ui_design_system
    consumes:
      capabilities: [unified_design_tokens, universal_look_and_feel_system, multi_surface_layouts, public_product_and_admin_portal_unification]
      specs: [.nb/context/contracts/ui_token_design_contract.yaml, .nb/context/contracts/component_telemetry_schema.json]
  - plan_id: master_parent_framework
    consumes:
      capabilities: [CAP-03, CAP-20, CAP-25, CAP-37]
      specs: [.nb/context/contracts/master_parent_framework_contract.yaml]
  successors: [ext_capability_compliance_documentation, ext_capability_regression_suite]
  emits:
    capabilities: [commercial_packaging_multi_tier_provisioner_ed25519_license_minting, decoupled_api_gateways_stripe_usage_billing_handlers, modern_frontend_corporate_web_systems, multi_tenant_saas_portals_postgresql_row_level_security, observability_hub_dashboard_real_time_telemetry_feeds, wcag_2_1_aa_core_web_vitals_quality_harnesses]
    specs: [.nb/context/contracts/portal_telemetry_schema.json, .nb/context/contracts/saas_portal_rpc_contract.yaml, .nb/context/rules/multitenant_isolation_invariants.md, .nb/context/rules/portal_rbac_security_rules.md]
---

# Layerable Context Engineering Plan: Enterprise SaaS & Corporate Portal Space (Concise Plan)

### Executive Overview & Domain Grounding

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework**. It injects web frontend systems, SaaS customer portals, billing gateways, commercial package provisioners, and real-time observability telemetry dashboards:

1. **Modern Frontend & Corporate Web Systems**: Next.js 14 App Router, dynamic MDX documentation, and Core Web Vitals ($< 1.2\text{s}$ LCP).
2. **Multi-Tenant SaaS Portals & Access Control**: PostgreSQL Row-Level Security (RLS), tenant isolation, and CMEK key brokerage.
3. **Commercial Package Provisioner & Licensing**: Automated tier packaging (`CommercialPackagerProvisioner`), cryptographic Ed25519 license minting, and cross-IDE/SaaS provisioning.
4. **Decoupled API Gateways & Billing Handlers**: Stripe billing webhooks and automated 15% token savings revenue-share calculation.
5. **Observability Hub Dashboard**: Live WebSocket and REST telemetry feed (`user/outputs/dashboard/index.html`) with interactive commercial provisioner console.

```mermaid
graph TD
  subgraph Frontend_Layer["Frontend & Corporate Portal Layer"]
    NextApp["Next.js 14 App Router / React"]
    ObservabilityUI["Observability Hub Dashboard"]
    CommercialUI["Commercial Provisioner Console"]
  end

  subgraph API_Gateway_Layer["API Gateway & Services (Rust Axum / Tokio)"]
    PortalServer["Portal Server (crates/percipience-server)"]
    KmsBroker["KMS & RLS Tenant Broker"]
    PackagerEngine["crates/percipience-packager"]
  end

  subgraph Platform_Core_Layer["Percipience Rust Platform"]
    PlatformCli["./percipience"]
    LedgerEngine["Merkle State Ledger"]
  end

  NextApp --> PortalServer
  ObservabilityUI --> PortalServer
  CommercialUI --> PortalServer
  PortalServer --> KmsBroker
  PortalServer --> PackagerEngine
  PortalServer --> PlatformCli
  PackagerEngine --> LedgerEngine
  PlatformCli --> LedgerEngine
```

---

## 1. Domain-Specific Quad-Space Mapping

- `.nb/context/contracts/`: `onboarding_contract.yaml`, `billing_meter_contract.yaml`, `commercial_provisioning_contract.yaml`, `observability_contract.yaml`
- `.nb/context/rules/`: `web_accessibility_rules.md`, `tenant_isolation_invariants.md`, `commercial_tier_permissioning_rules.md`
- `.nb/agentic/custom/agents/`: `agent_saas_portal_architect.yaml`, `agent_commercial_packager_provisioner.yaml`, `agent_billing_integration_engineer.yaml`, `agent_observability_frontend_specialist.yaml`
- `.nb/agentic/custom/workflows/`: `saas_portal_delivery_flow.yaml`, `commercial_packaging_provisioning_flow.yaml`
- `crates/percipience-server/`: Rust Axum & Tokio web/API server, WebSocket telemetry bus, and Connect-RPC endpoints
- `crates/percipience-packager/`: Multi-tier binary compiler, Ed25519 license minter, and multi-IDE provisioner
- `workplace/portal/`: Frontend corporate portal and UI assets embedded via `rust-embed`
- `workplace/modules/`: `mod_corp_site/`, `mod_saas_portal/`, `mod_billing_engine/`, `mod_api_gateway/`
- `user/outputs/`: Maturity reports, commercial bundle packages, and live dashboard feeds.

---

## 2. CLI & Layer Management

```bash
# Package layer bundle
./percipience layer pack --plan .nb/plan/l1/saas-portal-domain/concise.md --output .nb/bundles/saas_portal_domain.nbpack

# Apply layer bundle
./percipience layer apply --pack .nb/bundles/saas_portal_domain.nbpack --in-memory-only

# Commercial packaging & provisioning
./percipience commercial package --tier enterprise --tenant tenant_acme_fintech
./percipience commercial provision --tenant tenant_acme_fintech --tier enterprise --target all
```

## 4. Visual Delivery Pipelines & Stage Handled Contracts Governance

- **Portal Visualizer**: `resources.html` provides a dedicated subtab for inspecting the 7 delivery flows with interactive DAG progression, executor chips, and stage-handled contract schemas.
- **Endpoints**: `/api/observability/workflows` and `/api/observability/contract-detail` serve workflow metadata, stage DAGs, and raw contract contents.

---

## 5. Three-Variant Portal Refactoring (`percipience-server`)

`crates/percipience-server/` is refactored into three composable runtime variants selectable via `--mode <local|control-center|saas>` and gated at compile time via Cargo features (`local`, `control-center`, `saas`):

1. **(a) Local Workspace Portal (`--mode local`, feature `local`)**:
   - Emits signed `HeartbeatPacket` telemetry (`percipience-fleet`) to the Enterprise Control Center, serves local workspace observability endpoints (`/api/workspace/status`, `/api/plan/dag`, `/api/tokens/summary`, `/api/merkle/epochs`, `/api/events` SSE), and executes HMAC/OIDC-authenticated remote management actions (`gate`, `rulesync`, `docs-sync`, `quarantine`, `worktree`) via direct API or NAT-friendly pull-based command polling piggybacked on heartbeats.
   - **IDE Plugin Isolation Invariant**: IntelliJ IDEA, PyCharm, VS Code, and other IDE plugin bundles **MUST** compile/package **only** the `(a) local` variant (`--no-default-features --features local`) and explicitly exclude `(b) control-center` and `(c) saas`.
2. **(b) Enterprise Control Center (`--mode control-center`, feature `control-center`)**:
   - Ingests heartbeats (`POST /api/fleet/heartbeat`), consolidates workspace-level compliance (`plan audit-headers`, `rulesync check`, `S_SP` parity), dispatches remote commands (`POST /api/fleet/dispatch`), enforces RBAC/ReBAC & PII guardrails, and supports offline `.nblic` license bundle import.
3. **(c) SaaS Internet-Facing Portal (`--mode saas`, feature `saas`)**:
   - Serves public marketing showcase, Capabilities Matrix (`CAP-01`..`CAP-52`), Comparative Matrix, Architecture Reports (`multi_agentic_code_generation_comparison.md`), self-serve enterprise account onboarding (`POST /api/saas/accounts`) with Monthly/Yearly tier subscription (`GET/POST /api/saas/subscriptions`, `POST /api/saas/subscriptions/cancel`, 20% annual discount, 30d/365d license alignment) and CLI bootstrap generation, and Ed25519-signed `.nblic` license minting/revocation (`POST /api/saas/licenses/mint`, `/revoke`, `/status`) embedding `tenant_id`, `control_center_url`, and `max_seats`.
4. **License-Based Fleet & Tenant Binding (`.nblic`)**:
   - When a signed `.nblic` license is uploaded to a `(a) Local Workspace` node (`POST /api/workspace/license/upload`), the node binds to that license's `tenant_id` and `control_center_url` and emits telemetry exclusively for that tenant.
   - `(b) Enterprise Control Center` verifies incoming `HeartbeatPacket`s against imported/active `.nblic` licenses, enforces `max_seats` and revocation, ingests latest-snapshot telemetry (`tokens_saved`, `gross_savings_usd`, `merkle_commits`) without per-health-check double counting, and partitions fleet nodes, compliance snapshots, and remote command queues by `tenant_id`.
5. **Capability Compliance Documentation & Acceptance (`/compliance-docs`)**:
   - Both `(b) Control Center` and `(c) SaaS Portal` expose `/compliance-docs`, `GET /api/compliance/documentation` (JSON covering all 52 `CAP-*` capabilities), and `GET /api/compliance/documentation/markdown` (Markdown download), while `/onboarding` records `accepted_compliance_version` and `accepted_compliance_at` on `SaasAccount` (`ext_capability_compliance_documentation`).
