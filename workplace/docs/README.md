<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Documentation Hub</span>
</div>

# Percipience — Living Architecture & Documentation Hub

> **Maintained by**: `agent_living_doc_architect` (CAP-21)  
> **Last Synchronized**: 2026-12-11T00:00:00+00:00  
> **Canonical Location**: `workplace/docs/`

This directory is the single source of truth for all architecture, guides, standards, reports, and governance documentation for the **Neutron Binary Percipience** Context Engineering OS.

---

## How this documentation is organized

```
workplace/docs/
├── Core Architecture          architecture.md, module_catalog.md, sequence_flows.md,
│                              data_flow.md, entity_relationship.md, domain_extensions.md
├── domains/                   Per-domain deep dives (5 docs each: architecture, data_flow,
│   ├── intellij/              sequence, entity_relation, contracts_registry)
│   ├── vscode/
│   ├── saas_portal/
│   └── iot_mobile/
├── guides/                    Operational how-to guides for developers
├── standards/                 Ratified architectural invariants (Zero-Dial)
├── methodologies/             Engineering methodologies and protocols
├── templates/                 Reusable spec and ADR templates
├── reports/                   Scorecards, roadmaps, and audit reports
├── proposals/                 Approved RFCs and implementation plans
├── benchmarks/                Benchmark methodology and results
├── hitl/                      Human-in-the-Loop governance runbook
└── whitepapers/               Long-form technical whitepapers
```

---

## Core Architecture

The six core documents describe the platform as a whole. Start here.

| Document | What it covers |
| :--- | :--- |
| [architecture.md](architecture.md) | C4 topology, container boundaries, client interfaces, gateway enclave, and the 12 active layered plans |
| [module_catalog.md](module_catalog.md) | Public interface catalog for all 7 workplace modules and the 7-agent custom agent registry |
| [sequence_flows.md](sequence_flows.md) | End-to-end runtime sequence: Context Gateway → 7-stage Gatekeeper → Merkle seal → WORM vault |
| [data_flow.md](data_flow.md) | Ingestion pipeline: MVS → AST pruning → DAG orchestration → self-reflection → gatekeeper → ledger |
| [entity_relationship.md](entity_relationship.md) | Core ER schema: tenants, subscriptions, billing events, Merkle blocks, living docs, recovery points |
| [domain_extensions.md](domain_extensions.md) | Multi-domain overview: IDE plugins, decentralized audio, IoT/Mobile, SaaS Portal, Security Mesh, Enterprise UI |

---

## Domain Deep Dives (`domains/`)

Each domain folder holds five documents: architecture, data flow, runtime sequence, ER schema, and contracts registry.

| Domain | Description |
| :--- | :--- |
| [domains/intellij/](domains/intellij/README.md) | Kotlin plugin — PSI AST bridge, ToolWindow, SandboxPermissionBroker |
| [domains/vscode/](domains/vscode/README.md) | TypeScript extension — LSP host, status bar, webview dashboard |
| [domains/saas_portal/](domains/saas_portal/README.md) | Multi-tenant portal — 15 tabs, billing, observability, WORM audit |
| [domains/iot_mobile/](domains/iot_mobile/README.md) | BLE GATT telemetry, FreeRTOS firmware, dual-bank OTA, KMP mobile |

---

## Developer Guides (`guides/`)

| Guide | What it covers |
| :--- | :--- |
| [quickstart.md](guides/quickstart.md) | 90-second onboarding via Docker, IDE plugin, or CLI |
| [ci_gatekeeper.md](guides/ci_gatekeeper.md) | 7-stage autonomous gatekeeper — local, Docker, GitHub Actions, GitLab CI |
| [swarm_governance_guide.md](guides/swarm_governance_guide.md) | Dynamic DAG orchestrator, 5-pillar reflexion, CBAC tokens, Swarm REST API |
| [AGENT_PLUGIN_GUIDE.md](guides/AGENT_PLUGIN_GUIDE.md) | Scaffolding and lifecycle integration for custom CI/CD agent specialists |
| [context_gateway.md](guides/context_gateway.md) | Enclave-protected in-flight prompt injection and `.nbpack` hydration |
| [nbpack_architecture.md](guides/nbpack_architecture.md) | Encrypted binary envelope compilation and in-memory hydration |
| [docker_testing_guide.md](guides/docker_testing_guide.md) | Hermetic multi-container harness (Portal :3000, Daemon :8585, test runner) |
| [surgical_rollback.md](guides/surgical_rollback.md) | Sub-module rollback without touching sibling modules |
| [saas_portal_sitemap.md](guides/saas_portal_sitemap.md) | All 15 portal tabs, routes, and authenticated Client Space |

---

## Architectural Standards (`standards/`)

Ratified invariants — these are not configurable. All dials have been decommissioned per the [Solution Simplification Plan](proposals/solution_simplification_plan.md).

| Standard | Invariant |
| :--- | :--- |
| [ast_skeletonization_standard.md](standards/ast_skeletonization_standard.md) | 6D Tree-Sitter body pruning — 70–85% token reduction, 100% interface preservation |
| [self_healing_convergence_standard.md](standards/self_healing_convergence_standard.md) | 3-turn repair ceiling, 15% flaky variance threshold, `STRICT_BLOCK` wire-contract rule |
| [swarm_graph_integrity_standard.md](standards/swarm_graph_integrity_standard.md) | Kahn acyclicity, depth ≤ 3, node ≤ 20, HMAC-SHA256 CBAC 1-hour token leases |

---

## Methodologies (`methodologies/`)

| Document | What it covers |
| :--- | :--- |
| [attention_slicing_standard.md](methodologies/attention_slicing_standard.md) | The ratified 15/25/35/10/15 prompt budget distribution and why it's invariant |
| [token_optimization_guide.md](methodologies/token_optimization_guide.md) | AST pruning modes, 6D compression, prompt cache prefix pinning, FinOps ledger |
| [anti_drift_protocol.md](methodologies/anti_drift_protocol.md) | Specification-to-code parity checking, reverse AST reconciliation, semantic drift repair |

---

## Reports & Scorecards (`reports/`)

| Report | What it covers |
| :--- | :--- |
| [context_maturity_report.md](reports/context_maturity_report.md) | 6-dimensional maturity scorecard — composite 0.98 (Enterprise Grade) |
| [token_savings_report.md](reports/token_savings_report.md) | Live FinOps metrics: 54 M tokens saved, $138 net customer ROI |
| [token_savings_whitepaper.md](reports/token_savings_whitepaper.md) | Empirical 51% token reduction case study and ROI methodology |
| [autonomous_cicd_roadmap.md](reports/autonomous_cicd_roadmap.md) | Phase 1–4 roadmap; Phases 1–2 delivered, Phase 3 active |
| [agentic_workspace_sdlc_review.md](reports/agentic_workspace_sdlc_review.md) | 20-gap architectural audit and remediation status |
| [autonomous_agentic_cicd_plan_review.md](reports/autonomous_agentic_cicd_plan_review.md) | Plan viability review — all 13 plans verified at 100% parity |
| [nb_review_and_organization_report.md](reports/nb_review_and_organization_report.md) | `.nb/` reorganization, deduplication, and zero-regression record |
| [agent_quality_scorecard.md](reports/agent_quality_scorecard.md) | 5-metric agent benchmark: 100% TSR, 0.98 semantic parity, A+ grade |
| [competitive_differentiation_matrix.md](reports/competitive_differentiation_matrix.md) | 5-way comparison vs Cursor, LangSmith, Arize Phoenix, AutoGen, GitHub Actions |
| [investor_presentation.md](reports/investor_presentation.md) | 5-page executive briefing — market thesis, product, traction, financials |

---

## Proposals & RFCs (`proposals/`)

| Document | Status |
| :--- | :--- |
| [solution_simplification_plan.md](proposals/solution_simplification_plan.md) | ✅ Implemented — Zero-Dial Convention-Over-Configuration architecture |
| [commercial_license_management_plan.md](proposals/commercial_license_management_plan.md) | ✅ Implemented — Ed25519 license minting, tier gating, post-payment self-generation |
| [rfc_containerized_worktree_swarms.md](proposals/rfc_containerized_worktree_swarms.md) | 🔵 Proposed — Docker-isolated swarm worktrees with per-container gating |

---

## Benchmarks (`benchmarks/`)

| Document | What it covers |
| :--- | :--- |
| [methodology.md](benchmarks/methodology.md) | Benchmark execution parameters, fixtures, and measurement methodology |
| [workflow_durability_analysis.md](benchmarks/workflow_durability_analysis.md) | Autonomous workflow recovery and multi-turn durability metrics |

---

## HITL Governance (`hitl/`)

| Document | What it covers |
| :--- | :--- |
| [hitl_governance_runbook.md](hitl/hitl_governance_runbook.md) | Context poisoning and flaky test quarantine — protocols, storage, and current status |

---

## Templates (`templates/`)

| Template | Purpose |
| :--- | :--- |
| [mvs_feature_spec.md](templates/mvs_feature_spec.md) | Minimum Viable Specification template for feature requirements |
| [mvs_adr_blueprint.md](templates/mvs_adr_blueprint.md) | Architecture Decision Record template with Mermaid diagrams |
| [custom_domain_layer_template.md](templates/custom_domain_layer_template.md) | Boilerplate for overlaying a new domain layer onto the platform |

---

## Whitepapers (`whitepapers/`)

| Document | What it covers |
| :--- | :--- |
| [anti_drift_and_handover_whitepaper.md](whitepapers/anti_drift_and_handover_whitepaper.md) | Long-form treatment of semantic drift, multi-agent handover integrity, and recovery |

---

## Plan Tier Matrix

Governed by [`.nb/plan/master/parent-master-free-plan/detailed.md`](/.nb/plan/master/parent-master-free-plan/detailed.md). Four commercial tiers:

| Tier | Seats | Worktrees | Audits/mo | Key Capabilities |
| :--- | :---: | :---: | :---: | :--- |
| **Free Community** | 1 | 1 | 500 | Local AST pruning, Merkle core, CLI |
| **Team** | 15 | 5 | 5,000 | Custom agent creation, worktree leases |
| **Business** | 50 | 20 | 25,000 | NBPack compilation, full platform APIs |
| **Enterprise** | ∞ | ∞ | ∞ | Private VPC, WORM egress, Swarm Triad |

---

## Generation instructions for `agent_living_doc_architect`

When regenerating this documentation set, follow these rules:

1. **Branding band first** — Every `.md` file must open with the `<div style="background:#0A1628...">` Neutron Binary LLC band. The `section` label in the band's trailing span identifies the doc's section in the hub.
2. **No duplicates** — `templates/` is the canonical home for `mvs_feature_spec.md` and `mvs_adr_blueprint.md`. Do not recreate them in `guides/`.
3. **Domain files go in `domains/<name>/`** — Never create flat `<domain>_architecture.md` files at the doc root. Each domain has exactly five files: `architecture.md`, `data_flow.md`, `sequence.md`, `entity_relation.md`, `contracts_registry.md`, plus a `README.md` index.
4. **HITL is one runbook** — `hitl/hitl_governance_runbook.md` is the single HITL document. Machine-generated incident logs belong in `user/hitl/`, not here.
5. **No task trackers** — TODO lists, raw incident log dumps (repetitive `Q_INC_ROLLBACK_*` entries), and task backlog files are not documentation. Keep them in `user/` or `TODO.md` at the workspace root.
6. **Standards vs methodologies** — `standards/` holds ratified Zero-Dial invariants. `methodologies/` holds living engineering protocols that evolve.
7. **Sync header** — After any update, refresh the `Last Synchronized` timestamp at the top of this README and in every modified doc's `> **Autonomously Synchronized**` metadata line.
