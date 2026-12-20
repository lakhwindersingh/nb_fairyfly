---
capability_rating: "L1"
plan_type: "layerable_domain_plan"
plan_id: "domain_saas_portal"
name: "Enterprise SaaS, Corporate Portals & Web Platform Ecosystem"
parent_master_plan: ".nb/plan/master/parent-master-plan/detailed.md"
tier_mapping:
  tier_2: "Enterprise Domain Rules & Wire Contracts (.nb/context/contracts/, .nb/context/rules/)"
  tier_3: "Specialist Subagents & Delivery Workflows (.nb/agentic/custom/agents/, .nb/agentic/custom/workflows/)"
model_tiering_policy:
  provider_agnostic: true
  tier_a_model: "claude-3-7-sonnet / pro"
  tier_b_model: "claude-3-5-haiku / flash"
  tier_a_reference_models: ["claude-3-7-sonnet", "gemini-2.0-pro", "gpt-4o", "deepseek-r1"]
  tier_b_reference_models: ["claude-3-5-haiku", "gemini-2.0-flash", "gpt-4o-mini"]
environment_toolchain:
  node_version: ">= 20.0.0"
  package_manager: "pnpm (>= 9.0.0)"
  framework: "Next.js 14+ / React 18 / Tailwind CSS"
  database: "PostgreSQL 16 + Prisma / Drizzle ORM"
  dependency_specs: ["package.json"]
shared_infrastructure:
  - "SaaS Multi-Tenant Billing Gateway & Stripe Integration"
  - "Next.js Edge Middleware Session Invariants"
  - "Tamper-Evident Merkle State Hash Chain (.nb/context/ledger/context_ledger.yaml)"
  - "Playwright E2E Verification Suite"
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

# Layerable Context Engineering Plan: Enterprise SaaS & Corporate Portal Space — Detailed Implementation Guide

### Executive Overview & Domain Grounding

<!-- Plan Co-Location Notice -->
> **Co-Located Agent Specifications**: Agent definitions for this plan are stored along-with the plan in [`.nb/agentic/custom/agents/`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/agentic/custom/agents/) and embedded directly in Section 3. In newly created projects where the `agentic/` directory does not yet exist, `./bin/percipience layer apply` automatically extracts and hydra-instantiates these files into `.nb/agentic/custom/agents/`.

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework** (`master/parent-master-plan/concise.md`). While the parent framework governs universal poly-module lifecycle orchestration, cryptographic Merkle state verification, AST token compression, and autonomous CI/CD, this domain layer injects web frontend systems, SaaS customer portals, billing gateways, commercial packaging and provisioning engines, and real-time observability telemetry dashboards:

1. **Modern Frontend & Corporate Web Systems**:
   - Modern Jamstack / SSR frontend architectures (Next.js 14 App Router, React Server Components, Astro, Tailwind CSS).
   - Strict performance and accessibility standards: Core Web Vitals ($< 1.2\text{s}$ LCP, $0.00$ CLS), WCAG 2.1 AA compliance, and responsive multi-device layouts.
   - Dynamic MDX documentation engines rendering interactive Mermaid sequence diagrams, living architectural DAGs, and interactive AST token ROI calculators.

2. **Multi-Tenant SaaS Portals & Access Control**:
   - Secure customer onboarding and workspace management with fine-grained RBAC (Role-Based Access Control) and OAuth2 / OIDC authentication flows.
   - Multi-tenant data partitioning, tenant-isolated workspace contexts, and zero-leakage security boundaries.
   - Self-serve project registration, Bring Your Own Repository (BYOR) Git integrations, and customer-managed encryption key (CMEK) brokerage.

3. **Commercial Packaging, Multi-Tier Provisioner & License Engine**:
   - Automated commercial packaging engine (`CommercialPackagerProvisioner`) assembling tier-specific distributions (`plan_free`, `plan_team`, `plan_business`, `plan_enterprise`).
   - Cryptographic Ed25519 / SHA-256 license minting, capability filtering, and seamless multi-target runtime provisioning across IntelliJ IDEA plugins, VSCode extensions, and Cloud SaaS Portal gateways.
   - Fine-grained RBAC permission matrix enforcement preventing feature escalation.

4. **Decoupled API Gateways & Billing Handlers**:
   - High-throughput API gateway layer (FastAPI / Node.js Express / Go Gin) bridging external user clients to internal `.nb/` platform orchestration engines.
   - Stripe / Paddle usage-based metering, subscription lifecycle webhooks, and the automated 15% token savings revenue-share calculation backed by the SHA-256 Merkle accounting ledger.

5. **Observability Hub Dashboard & Telemetry Feeds**:
   - Single-Pane-of-Glass living visualizer (`user/outputs/dashboard/index.html`) featuring dedicated tabs:
     1. Executive Overview & System Topology
     2. Context Attention & Token FinOps Meters
     3. Merkle DAG Block Explorer & Time-Travel Debugger
     4. Real-Time Swarm Worktree Status & CI/CD Telemetry
     5. Context Maturity Scorecard (6D Radar Chart)
     6. Commercial Package Provisioner & Tier Licensing Control Plane
   - Real-time WebSocket/SSE event bus streaming live subagent actions, AST file modifications, and PR Gatekeeper evaluations.

6. **Three-Variant Portal Refactoring & IDE Plugin Isolation**:
   - **Variant (a) Local Workspace Portal (`--mode local`, Cargo feature `local`)**: Runs on developer workstations/CI runners; emits `HeartbeatPacket`s to the Control Center, exposes local observability endpoints, and accepts HMAC-signed remote management commands (`gate`, `rulesync`, `docs-sync`, `quarantine`, `worktree`) via HTTP or pull-based command polling piggybacked on heartbeats. **IDE plugins (IntelliJ/PyCharm, VS Code) MUST only bundle Variant (a) and explicitly exclude Variants (b) and (c).**
   - **Variant (b) Enterprise Control Center (`--mode control-center`, Cargo feature `control-center`)**: Central command plane ingesting heartbeats (`POST /api/fleet/heartbeat`), consolidating workspace compliance heatmaps, dispatching remote commands (`POST /api/fleet/dispatch`), and importing offline `.nblic` license bundles.
   - **Variant (c) SaaS Internet-Facing Portal (`--mode saas`, Cargo feature `saas`)**: Public marketing showcase, Capabilities Matrix, Comparative Matrix, Architecture Reports, self-serve enterprise account creation (`POST /api/saas/accounts`) with one-line CLI bootstrap generation, and signed `.nblic` tier license minting/revocation (`POST /api/saas/licenses/mint`, `/revoke`, `/status`) embedding `tenant_id`, `control_center_url`, and `max_seats`.
   - **License-Based Fleet & Tenant Binding**: Uploading a signed `.nblic` into a `(a) Local Workspace` node (`POST /api/workspace/license/upload`) binds that node exclusively to the license's `tenant_id` and `control_center_url`. `(b) Enterprise Control Center` validates `tenant_id`, `license_id`, revocation, and `max_seats` on `POST /api/fleet/heartbeat` and isolates fleet nodes, compliance heatmaps, and remote command queues per tenant.

---

## 1. Domain-Specific Quad-Space Mapping

```
.
├── .nb/context/
│   ├── contracts/
│   │   ├── onboarding_contract.yaml        # Tenant onboarding, BYOR repo link & CMEK schema
│   │   ├── billing_meter_contract.yaml     # Usage-based metering & 15% rev-share calculation schema
│   │   ├── commercial_provisioning_contract.yaml # Commercial package & multi-target provisioning schema
│   │   └── observability_contract.yaml     # Real-time WebSocket telemetry event schema
│   └── rules/
│       ├── web_accessibility_rules.md      # WCAG 2.1 AA, Lighthouse performance (>95) & SEO invariants
│       ├── tenant_isolation_invariants.md  # Multi-tenant data segregation, RLS & workspace isolation
│       └── commercial_tier_permissioning_rules.md # Zero-trust tier boundaries & license invariants
├── .nb/agentic/
│   └── custom/
│       ├── agents/
│       │   ├── agent_saas_portal_architect.yaml       # Domain Expert: Next.js, API Gateway, RBAC, Multi-tenancy
│       │   ├── agent_commercial_packager_provisioner.yaml # Domain Expert: Multi-Tier Packaging & Provisioning
│       │   ├── agent_billing_integration_engineer.yaml # Subagent: Stripe/Paddle, Webhooks & Metering Ledger
│       │   └── agent_observability_frontend_specialist.yaml # Subagent: Tailwind, Dashboard UI, WebSocket Visualizer
│       └── workflows/
│           ├── saas_portal_delivery_flow.yaml          # Onboarding -> Billing -> UI Dashboard -> Gateway -> Verifier
│           └── commercial_packaging_provisioning_flow.yaml # Spec Retrieval -> Tier Filtering -> Sealing -> Provisioning
├── crates/
│   ├── percipience-server/                        # Rust Axum & Tokio web/API server, Connect-RPC & telemetry bus
│   └── percipience-packager/                      # Multi-tier binary compiler, Ed25519 minter & IDE provisioner
├── workplace/
│   ├── docs/
│   │   ├── saas_portal_architecture.md            # System C4 component topologies & module interfaces (Mermaid)
│   │   ├── saas_portal_sequence.md                # End-to-end execution sequence flows (Mermaid)
│   │   ├── saas_portal_data_flow.md               # Topological data flow & contract exchange DAGs (Mermaid)
│   │   ├── saas_portal_entity_relation.md         # Entity-relationship & state transition models (Mermaid)
│   │   └── saas_portal_contracts_registry.md      # Machine-readable contract registry & artifact handoff matrix
│   ├── portal/                                    # Modular Percipience SaaS Portal & Static Assets (rust-embed)
│   │   ├── src/                                   # Frontend web application (Next.js 14 / React)
│   │   ├── content/                               # Centralized JSON content manager (tiers, SLAs, metadata)
│   │   ├── templates/                             # Modular HTML templates & UI views
│   │   └── static/                                # Externalized CSS (portal.css) and JS (head_nav.js, portal_app.js)
│   └── modules/
│       ├── mod_corp_site/                         # Public marketing site, MDX docs, AST ROI calculator
│       ├── mod_saas_portal/                       # Tenant customer portal, RBAC, commercial provisioner UI
│       ├── mod_billing_engine/                    # Stripe webhook consumers, usage metering & rev-share logic
│       └── mod_api_gateway/                       # Unified REST & WebSocket telemetry gateway with /api/commercial
└── user/
    ├── inputs/
    │   ├── tenant_onboarding_config.yaml          # Tenant identity, Git provider credentials, billing plan tier
    │   └── branding_tokens.json                   # Theme colors, typography, logos and navigation schemas
    ├── hitl/
    │   └── poisoning_quarantine.md                # Quarantined frontend bundles or corrupted tenant records
    └── outputs/
        ├── dashboard/
        │   └── index.html                         # Unified Observability Hub & Commercial Provisioner Dashboard
        ├── telemetry_feed.json                    # Real-time telemetry snapshot for dashboard consumption
        └── context_maturity_report.md             # 6-dimensional context scorecard with SaaS audit
```

---

## 2. Wire Contracts & Safety Invariants (`.nb/context/contracts/`, `.nb/context/rules/`)

### 2.1. Tenant Onboarding Contract (`.nb/context/contracts/onboarding_contract.yaml`)
```yaml
schema_version: "2.0.0"
contract_id: "tenant_onboarding_contract"
required_fields:
  - tenant_id
  - organization_name
  - billing_tier
  - byor_vcs_provider
  - admin_email
properties:
  tenant_id: { type: "string", format: "uuid" }
  organization_name: { type: "string", minLength: 2, maxLength: 100 }
  billing_tier: { type: "string", enum: ["free", "team", "business", "enterprise"] }
  byor_vcs_provider: { type: "string", enum: ["github_enterprise", "gitlab_self_managed", "bitbucket_dc"] }
  cmek_key_arn: { type: "string", nullable: true }
```

### 2.2. Commercial Provisioning Contract (`.nb/context/contracts/commercial_provisioning_contract.yaml`)
```yaml
schema_version: "2.0.0"
contract_id: "commercial_provisioning_contract"
required_fields:
  - tenant_id
  - tier
  - target
  - timestamp
properties:
  tenant_id: { type: "string" }
  tier: { type: "string", enum: ["plan_free", "plan_team", "plan_business", "plan_enterprise"] }
  target: { type: "string", enum: ["all", "mod_intellij_plugin", "mod_vscode_extension", "saas_portal_gateway"] }
  license_metadata: { type: "object" }
  timestamp: { type: "string", format: "date-time" }
```

### 2.3. Billing Metering & Rev-Share Contract (`.nb/context/contracts/billing_meter_contract.yaml`)
```yaml
schema_version: "2.0.0"
contract_id: "billing_meter_contract"
required_fields:
  - tenant_id
  - billing_period
  - baseline_tokens
  - optimized_tokens
  - token_reduction_percentage
  - gross_savings_usd
  - net_rev_share_15pct_usd
properties:
  tenant_id: { type: "string" }
  billing_period: { type: "string" }
  baseline_tokens: { type: "integer" }
  optimized_tokens: { type: "integer" }
  token_reduction_percentage: { type: "number" }
  gross_savings_usd: { type: "number" }
  net_rev_share_15pct_usd: { type: "number" }
```

---

## 3. Specialized Domain Subagents & Workflows (`.nb/agentic/custom/`)

### 3.1. `.nb/agentic/custom/agents/agent_saas_portal_architect.yaml`
- **Role**: Next.js App Router, Gateway Architecture, RBAC & Multi-Tenant Security Auditor
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_saas_arch_01`
- **Module Scope**: `workplace/modules/mod_saas_portal/`, `workplace/modules/mod_api_gateway/`

### 3.2. `.nb/agentic/custom/agents/agent_commercial_packager_provisioner.yaml`
- **Role**: Commercial Packaging, Multi-Tier Asset Filtering, Cryptographic License Minting & IDE Provisioner
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_commercial_01`
- **Module Scope**: `crates/percipience-packager/`, `workplace/modules/mod_saas_portal/`

### 3.3. `.nb/agentic/custom/agents/agent_billing_integration_engineer.yaml`
- **Role**: Stripe/Paddle Subscriptions, Usage-Based Metering & Rev-Share Ledger Engineer
- **Model Tier**: `Tier_B` (`claude-3-5-haiku / flash`, `gemini-2.0-flash`, `gpt-4o-mini`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_billing_01`
- **Module Scope**: `workplace/modules/mod_billing_engine/`

### 3.4. `.nb/agentic/custom/agents/agent_observability_frontend_specialist.yaml`
- **Role**: Tailwind CSS, 5-Tab Observability Hub UI & Real-Time WebSocket Telemetry Specialist
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_observability_01`
- **Module Scope**: `workplace/modules/mod_corp_site/`, `user/outputs/dashboard/`

---

## 4. Virtual End-to-End Emulation Bridge

```mermaid
sequenceDiagram
  autonumber
  participant Cust as Enterprise Customer
  participant Next as SaaS Portal (Next.js 14 App Router)
  participant Gateway as API Gateway (crates/percipience-server Axum)
  participant Packager as crates/percipience-packager
  participant Core as Percipience Rust Runtime (./percipience)
  participant Stripe as Stripe Billing Gateway
  participant Ledger as Merkle Accounting Chain (.nb/context/ledger)

  Note over Cust,Next: 1. Customer Onboarding & BYOR Workspace Provisioning
  Cust->>Next: Register Organization & link GitHub Enterprise repo
  Next->>Gateway: POST /api/v1/onboard (onboarding_contract.yaml)
  Gateway->>Core: Execute: ./percipience byor init --repo-url ...
  Core->>Ledger: Commit Genesis Block RP_TENANT_INIT_001
  Gateway-->>Next: Return Workspace Ready + Telemetry Stream URL

  Note over Cust,Packager: 2. Commercial Tier Provisioning & License Minting
  Cust->>Next: Upgrade Subscription to Enterprise Dedicated
  Next->>Gateway: POST /api/commercial/provision
  Gateway->>Packager: provision_target(tenant_id, "plan_enterprise", target="all")
  Packager->>Ledger: Seal License Minting Merkle Block
  Packager-->>Gateway: Deployed signed licenses to IntelliJ, VSCode & SaaS Gateway
  Gateway-->>Next: Provisioning Complete (All Capabilities Unlocked)

  Note over Next,Ledger: 3. Real-Time Observability & AST Token Metering
  Next->>Gateway: WebSocket connect: /ws/telemetry
  Core->>Gateway: Stream Merkle Block hashes & AST Token Compression Receipts
  Gateway-->>Next: Push WebSocket Frame (Visualizer refreshed in < 45ms)

  Note over Gateway,Stripe: 4. Usage Metering & 15% Token Savings Rev-Share Billing
  Gateway->>Core: Query Monthly Token Savings (tokens_summary)
  Core-->>Gateway: Return: 42.8M tokens saved ($856 baseline savings)
  Gateway->>Ledger: Validate Merkle Cryptographic Receipts
  Gateway->>Stripe: Report Usage: 15% Rev-Share = $128.40 + Base Tier ($12,499)
  Stripe-->>Cust: Generate Unified Usage Invoice
```

---

## 5. Domain-Specific Surgical Rollback & Poisoning Defense

```mermaid
sequenceDiagram
  autonumber
  participant Agent as agent_saas_portal_architect
  participant WT as Ephemeral Worktree (.nb/workspaces/mod_saas_portal)
  participant Gate as Percipience Gatekeeper (Stage 3 & 4)
  participant Sentinel as RLS & Accessibility Sentinel
  participant Ledger as Context Ledger (.nb/context/ledger)

  Agent->>WT: Introduce SQL query bypassing tenant_id WHERE clause
  WT->>Gate: Submit PR increment
  Gate->>Sentinel: Run AST Static Security Analyzer & RLS Linter
  Sentinel-->>Gate: DETECTED - CrossTenantLeakageRisk: Table 'tenant_projects' queried without tenant isolation policy!
  Gate->>Sentinel: Trigger Surgical Rollback for mod_saas_portal
  Sentinel->>WT: Reset mod_saas_portal to RP_SAAS_PREV
  Sentinel->>Ledger: Record quarantine event in user/hitl/poisoning_quarantine.md
  Sentinel->>Ledger: Seal Merkle Block RP_POISON_ROLLBACK_SAAS
  Gate-->>Agent: Reject PR with security trace and mandate RLS compliance
```

---

## 6. Commercial Packaging & SaaS Control Plane Endpoints

### 6.1. API Gateway Endpoints (`crates/percipience-server` Axum / Connect-RPC)
- `GET /api/commercial/tiers`: Returns specifications, pricing, seats, worktrees, PR audits, and allowed engine matrix for all 4 commercial tiers.
- `GET /api/commercial/entitlements?tenant_id={id}`: Audits active tenant entitlements and quota utilization.
- `GET /api/commercial/packages`: Lists compiled commercial bundles and cryptographic SHA-256 hashes in `.nb/bundles/`.
- `POST /api/commercial/package`: Assembles and seals tier-filtered package bundle into `.nb/bundles/package_{tier}/`.
- `POST /api/commercial/provision`: Provisions tenant license and deploys runtime capabilities across IDE plugins and SaaS gateways.
- `POST /api/commercial/verify-permission`: Evaluates zero-trust RBAC permissions for given tenant and action.

### 6.2. Consuming the Commercial Engine in CLI
```bash
# Package a commercial tier
./percipience commercial package --tier enterprise --tenant tenant_acme_fintech

# Provision multi-IDE targets
./percipience commercial provision --tenant tenant_acme_fintech --tier enterprise --target all

# Audit billing entitlements
./percipience commercial audit-entitlements --tenant tenant_acme_fintech
```

## 7. Visual Delivery Pipelines & Stage Handled Contracts Hub

### 7.1. Interactive Pipeline & Contracts Explorer (`resources.html` & `portal_app.js`)
- The SaaS Portal **Resources** section includes a dedicated **🔄 Delivery Pipelines & Contracts** subtab:
  - **Pipeline Selector**: Switches between all 7 autonomous delivery flows.
  - **Visual DAG Flowchart**: Horizontal card progression with stage numbering, executors, dependencies, and contract chips.
  - **Stage Handled Contracts Registry**: Full-width data table detailing stage ID, executor, handled contracts, schema type, gate action, and description.
  - **Live Schema Inspector**: Modal/drawer loading contract schema content directly from `/api/observability/contract-detail`.

### 7.2. Backend Endpoints (`crates/percipience-server`)
- `GET /api/observability/workflows`: Dynamically parses and serves all 7 delivery workflows with stages and `handled_contracts`.
- `GET /api/observability/contract-detail?path={path}`: Safely retrieves and returns contract schema contents from `.nb/context/contracts/`.
