# Neutron Binary Percipience (`nb_fairyfly`)
**Enterprise Context Engineering OS, Autonomous CI/CD Gatekeeper & Model Context Protocol (MCP) Hub**

[![License](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-1.99.0%20(2021%20edition)-orange.svg)](https://www.rust-lang.org/)
[![Runtime](https://img.shields.io/badge/Runtime-Native%20Mach--O%20arm64%20(v3.0.0)-blue.svg)](.nb/bin/percipience)
[![Tests](https://img.shields.io/badge/Tests-25%2F25%20Cargo%20Passed%20(100%25)-brightgreen.svg)](workplace/crates/)
[![Architecture](https://img.shields.io/badge/Architecture-Quad--Space%20Partitioning-emerald.svg)](HOWTO_WORKSPACE_GUIDE.md)
[![Operating Mode](https://img.shields.io/badge/Operating%20Mode-Multi--Module%20(Play%203)-blueviolet.svg)](HOWTO_WORKSPACE_GUIDE.md)
[![Context Maturity](https://img.shields.io/badge/Context%20Maturity-0.98%20(Enterprise)-green.svg)](workplace/docs/reports/context_maturity_report.md)
[![MCP Protocol](https://img.shields.io/badge/MCP-Compliant-orange.svg)](.claude/mcp.json)

---

## 📖 Operational Documentation & Key References

- 📘 **[HOWTO_WORKSPACE_GUIDE.md](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/HOWTO_WORKSPACE_GUIDE.md)**: Complete Step-by-Step Operator & Developer Guide for running autonomous derivation, managing isolated Git worktrees, handling context poisoning, executing surgical rollbacks, and verifying Merkle block chains.
- 🏛️ **[Parent Master Context Engineering Plan](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/plan/master/parent-master-plan/detailed.md)**: Foundational specification defining the core capabilities, Quad-Space clean partitioning, Merkle DAG ledger engine, and multi-tier commercial models.
- 🔌 **[IntelliJ IDEA & PyCharm Plugin Plan](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/plan/l1/intellij-pycharm-plugin/detailed.md)**: Layerable L1 domain plan detailing JetBrains Platform SDK integration, PSI AST token reduction, ToolWindow Control Plane, and out-of-the-box Claude MCP auto-provisioning.
- 🚀 **[Play 3: Enterprise Context Engineering OS Plan](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/play/CEaasS/play_3_enterprise_context_engineering_os_plan.md)**: Commercial enterprise master plan for Percipience as a B2B SaaS platform and CI/CD gatekeeper.
- 💻 **[Play 3 SaaS Portal & Corporate Site Plan](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/play/CEaasS/play_3_corp_site_saas_portal_plan.md)**: Engineering plan for the commercial web portal, self-serve tenant onboarding, Stripe billing, usage metering, and observability dashboard.
- 📚 **[Workplace Documentation Hub](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/docs/README.md)**: Single canonical repository for all living documentation, architecture diagrams, sequence flows, methodologies, benchmark analyses, guides, and reports.

---

## 🚀 Quick Start (3 Minutes)

```bash
# 1. Inspect native Rust binary runtime (version 3.0.0)
./.nb/bin/percipience --version
# Or via root alias
./percipience --version

# 2. Run automated 7-stage pre-merge gatekeeper verification
./percipience gate

# 3. Verify cryptographic Merkle chain ledger continuity (0 broken links)
./percipience audit

# 4. Run automated Rust workspace test pyramid (25 tests across 7 crates)
cargo test --workspace

# 5. Inspect 6-vector dynamic semantic parity across active plans
./percipience parity recalculate

# 6. Start the interactive Percipience Axum HTTP / Telemetry Gateway
./percipience server --port 3000
# Gateway live on http://127.0.0.1:3000/
```

---

## 🏛️ System Architecture: Quad-Space Partitioning

Percipience organizes repositories into four strictly bounded spaces to prevent prompt pollution, enable deterministic agent execution, and guarantee cryptographic auditability:

```text
nb_fairyfly/
├── .claude/         # 🤖 Model Context Protocol (MCP) & AI Agent Workspace Bindings
│   ├── mcp.json     # MCP server endpoints (percipience native binary, ast_optimizer, gatekeeper, merkle_auditor)
│   └── settings.json# Claude model routing, rules, and specialist agent registry
├── .nb/             # ⚙️ Platform Context Engineering OS (Control Plane)
│   ├── bin/         # Native compiled Percipience CLI runtime (.nb/bin/percipience)
│   ├── config/      # Platform configurations (billing_plans, token_compression_rules, byor)
│   ├── context/     # Governance, schemas, wire contracts, Merkle ledger & recovery points
│   │   ├── contracts/   # Machine-readable wire contracts (.json / .yaml)
│   │   ├── rules/       # Domain safety invariants and threading rules
│   │   └── ledger/      # Immutable SHA-256 Merkle chain and FinOps savings ledger
│   ├── agentic/     # Prompt suites, workflows, custom agents & declarative runtime
│   ├── bundles/     # Packaged multi-tier IDE plugin bundles and sealed .nbpack layers
│   ├── core_legacy/ # Archived legacy Python runtime engines (superseded by native Rust)
│   ├── scripts/     # Operational hooks & developer automation
│   ├── tests/       # Platform CI/CD verification suites
│   └── plan/        # Governing parent plans, Schema v3.0 manifests & validation scripts
├── workplace/       # 🔨 Source Code, Crates & Layered Domain Implementations
│   ├── crates/      # Native Rust Workspace Crates:
│   │   ├── percipience-core         # Merkle DAG ledger, AST pruner, 6-vector parity, self-healing
│   │   ├── percipience-security     # Secret masking, handoff HMAC mint/verify, prompt injection guard
│   │   ├── percipience-orchestrator # Dependency DAG resolver, cycle rejection, gatekeeper
│   │   ├── percipience-packager     # Multi-tier commercial provisioning & license generator
│   │   ├── percipience-server       # Axum telemetry gateway, metrics & health endpoints
│   │   ├── percipience-lsp          # Language Server Protocol & diagnostics engine
│   │   └── percipience-cli          # Unified CLI entry point & subcommands
│   ├── modules/     # Layered domain modules (mod_intellij_plugin, mod_vscode_extension, etc.)
│   ├── portal/      # Cloud SaaS Portal web server & FastAPI backend
│   ├── src/         # Web application frontend
│   ├── shared/      # DTOs, cross-module protocols & protobuf definitions
│   ├── config/      # Project configurations
│   ├── tests/       # Domain and integration test suites
│   └── docs/        # 📂 CANONICAL DOCUMENTATION (Living C4 diagrams, flows & reports)
└── user/            # 👤 Customer-Owned Inputs & Ephemeral Outputs
    ├── inputs/      # Minimum Viable Set (MVS) data tokens, schemas & event streams
    ├── hitl/        # Active quarantine manifests & human-in-the-loop incident records
    └── outputs/     # Observability dashboards & context maturity scorecards
```

---

## 🦀 Native Rust Workspace Crates (`workplace/crates/`)

The platform runtime is powered by 7 modular Rust crates under `workplace/crates/`:

| Crate | Directory | Purpose |
| :--- | :--- | :--- |
| **`percipience-core`** | [`workplace/crates/percipience-core`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-core) | Merkle DAG state ledger, canonical SHA-256 block hashing, AST pruner, semantic parity, diagnostic repair. |
| **`percipience-security`** | [`workplace/crates/percipience-security`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-security) | Zero-trust security mesh, secret masking, HMAC-SHA256 handoff tokens, prompt injection sentinels. |
| **`percipience-orchestrator`** | [`workplace/crates/percipience-orchestrator`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-orchestrator) | Topological DAG resolution, cycle freedom validation, multi-phase bootstrap engine, pre-merge gatekeeper. |
| **`percipience-packager`** | [`workplace/crates/percipience-packager`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-packager) | Commercial tier packaging (`Free`, `Team`, `Business`, `Enterprise`), license minting, artifact filtering. |
| **`percipience-server`** | [`workplace/crates/percipience-server`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-server) | High-performance Axum HTTP/telemetry service, `/health` and `/tiers` API endpoints. |
| **`percipience-lsp`** | [`workplace/crates/percipience-lsp`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-lsp) | Language Server Protocol bridge, JSON-RPC event handling, live code-space diagnostics. |
| **`percipience-cli`** | [`workplace/crates/percipience-cli`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/workplace/crates/percipience-cli) | Unified CLI binary linking all crates into `.nb/bin/percipience` and `./percipience`. |

---

## 🤖 Model Context Protocol (MCP) & Agent Interoperability

Percipience exposes a rich suite of local MCP tools allowing Anthropic Claude (Claude Code, Claude Desktop), Google Gemini, Cursor, Windsurf, and terminal autonomous agents to seamlessly invoke platform operations:

### Exposed MCP Servers ([`.claude/mcp.json`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.claude/mcp.json))
| Server Name | Command | Description |
| :--- | :--- | :--- |
| **`percipience`** | `./.nb/bin/percipience` | Unified native CLI execution interface for workflows, worktrees, and ledger audits. |
| **`ast_optimizer`** | `./.nb/bin/percipience tokens` | Polyglot AST skeletonization & prompt token pruner (60-85% savings). |
| **`gatekeeper`** | `./.nb/bin/percipience gate` | Automated 7-stage CI/CD gatekeeper validating wire contracts, security, and tests. |
| **`merkle_auditor`**| `./.nb/bin/percipience audit` | SHA-256 Merkle DAG state auditor, recovery point validator, and maturity scorecard. |
| **`worktree_manager`**| `./.nb/bin/percipience workflow` | Workflow state ledger persistence, replay recovery, and worktree coordination. |
| **`living_doc_engine`**| `./.nb/bin/percipience drift` | 6-Vector Semantic Parity validator and living architecture synchronizer. |
| **`sandbox_manager`**| `./.nb/bin/percipience bootstrap` | 5-Phase Deterministic Quad-Space Bootstrap Orchestration. |
| **`oidc_authenticator`**| `./.nb/bin/percipience commercial` | Commercial tier permissioning, multi-tenant RBAC/ReBAC, and license installation. |
| **`config_manager`**| `./.nb/bin/percipience registry` | Multi-LLM Agent & Workflow Registry Synchronizer. |

---

## 🧩 Multi-IDE Plugins: JetBrains & VSCode

The workspace includes first-class support for both IntelliJ IDEA/PyCharm and Visual Studio Code:

- **JetBrains IntelliJ / PyCharm Plugin (`workplace/modules/mod_intellij_plugin`)**:
  - Dockable 6-tab ToolWindow Control Plane: real-time Merkle DAG visualization, FinOps token meters, and JCEF living architecture documentation.
  - Dynamic Tier Action Matrix: Free (Gatekeeper/Audit/CI/CD), Team (+Worktrees/Agents/Drift), Business (+Packaging/Gateway), and Enterprise (+Swarm Triad/VPC/WORM Egress).
  - Embedded native Mach-O binary at `src/main/resources/percipience/bin/percipience`.
- **VSCode Extension (`workplace/modules/mod_vscode_extension`)**:
  - TreeView Activity Bar, Status Bar telemetry, and Command Palette actions for all Percipience operations.
  - Bundled native Mach-O binary at `percipience_runtime/bin/percipience`.

---

## 💳 Commercial Tier Matrix & Packaging

| Capability | Free Community (`plan_free`) | Team (`plan_team`) | Business (`plan_business`) | Enterprise Dedicated (`plan_enterprise`) |
| :--- | :---: | :---: | :---: | :---: |
| **Base Monthly Price** | **$0** | **$1,499** | **$4,499** | **$9,999** |
| **Included Seats** | 1 | 15 | 50 | Unlimited |
| **Concurrent Worktrees** | 1 | 5 | 20 | Unlimited |
| **Monthly PR Audits** | 500 | 5,000 | 25,000 | Unlimited |
| **AST Token Pruning (60-85%)** | ✅ | ✅ | ✅ | ✅ |
| **Merkle Chain State Auditing** | ✅ | ✅ | ✅ | ✅ |
| **Basic Autonomous CI/CD** | ✅ | ✅ | ✅ | ✅ |
| **Claude & MCP Agent Interop** | ✅ | ✅ | ✅ | ✅ |
| **Specialist Agents Registry** | ❌ | ✅ | ✅ | ✅ |
| **Dynamic Worktree Manager** | ❌ | ✅ | ✅ | ✅ |
| **Encrypted .nbpack Packaging**| ❌ | ❌ | ✅ | ✅ |
| **Multi-Tenant Gateway Provisioner**| ❌ | ❌ | ✅ | ✅ |
| **Private Air-Gapped VPC Enclave** | ❌ | ❌ | ❌ | ✅ |
| **Immutable WORM Cloud Egress** | ❌ | ❌ | ❌ | ✅ |

---

## ⚡ Unified CLI Commands

The unified Percipience CLI (`.nb/bin/percipience` or `./percipience`) provides comprehensive control:

```bash
# 1. Run 7-stage CI/CD gatekeeper check (AST prune, wire contracts, Merkle block seal)
./percipience gate

# 2. Audit Merkle DAG ledger continuity (validates SHA-256 chain and 0 broken links)
./percipience audit

# 3. Dynamic Semantic Parity recalculation across active plans (AST, contract, doc parity)
./percipience parity recalculate

# 4. FinOps token compression summary and savings reconciliation
./percipience tokens summary

# 5. Run 5-phase deterministic Quad-Space bootstrap orchestration
./percipience bootstrap --dry-run

# 6. Execute automated test suites across all tiers
./percipience test

# 7. Start the Axum HTTP telemetry and health gateway
./percipience server --port 3000

# 8. Manage multi-LLM agent registry and quota enforcement
./percipience registry sync
./percipience agent list

# 9. Pack plan distribution into sealed artifact (Business+ tier)
./percipience pack --plan master_parent_framework

# 10. Swarm execution, multi-model consensus, and agentic coordination
./percipience swarm execute --workflow default
```

---

## 🌐 Multi-Repository Synchronization

The Percipience framework engine continuously synchronizes the native Rust runtime, Schema v3.0 plan manifests, and Merkle ledger gatekeepers across 9 active target repositories via [`.nb/plan/scripts/sync_to_external_repos.py`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/plan/scripts/sync_to_external_repos.py):

- `nb_suno` (`/Users/lakhwinder/IdeaProjects/nb_suno`)
- `nb_suno_urdu` (`/Users/lakhwinder/IdeaProjects/nb_suno_urdu`)
- `nb_beehive` (`/Users/lakhwinder/PycharmProjects/nb_beehive`)
- `nb_waspnest` (`/Users/lakhwinder/PycharmProjects/nb_waspnest`)
- `nb_spanishfly` (`/Users/lakhwinder/PycharmProjects/nb_spanishfly`)
- `nb_cicada` (`/Users/lakhwinder/RustroverProjects/nb_cicada`)
- `nb_antwalk` (`/Users/lakhwinder/RustroverProjects/nb_antwalk`)
- `nb_bugs` (`/Users/lakhwinder/RustroverProjects/nb_bugs`)
- `nb_beetlewing` (`/Users/lakhwinder/PycharmProjects/nb_beetlewing`)

Run synchronization at any time:
```bash
python3 .nb/plan/scripts/sync_to_external_repos.py
```

---

For complete step-by-step developer workflows, see **[HOWTO_WORKSPACE_GUIDE.md](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/HOWTO_WORKSPACE_GUIDE.md)**.
