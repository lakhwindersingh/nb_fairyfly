---
plan_type: "layerable_domain_plan"
plan_id: "domain_intellij_pycharm_plugin"
name: "IntelliJ IDEA & PyCharm IDE Plugin, PSI AST Analysis & Percipience Control Plane Space"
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
  layer: 1
  predecessors:
  - plan_id: master_parent_framework
    consumes:
      capabilities: [CAP-03, CAP-05, CAP-37]
      specs: [.nb/context/contracts/master_parent_framework_contract.yaml]
  successors: []
  emits:
    capabilities: [coroutine_based_background_cli_execution_service, dynamic_tier_aware_control_plane_action_button_matrix, in_editor_annotators_gutter_icons_quick_fix_intentions, jcef_chromium_embedded_living_visualizer, jetbrains_platform_sdk_toolwindow_control_plane, model_context_protocol_interoperability_across_all_bundles, offline_local_filesystem_plugin_auto_upgrade, program_structure_interface_multi_language_ast_pruning, tier_gated_autonomous_delivery_workflow_git_hook_bundling]
    specs: [.nb/context/contracts/jetbrains_air_ide_bridge.yaml, .nb/context/contracts/psi_ast_telemetry_schema.json, .nb/context/rules/psi_threading_invariants.md, .nb/context/rules/zero_trust_sandbox_rules.md]
---

# Layerable Context Engineering Plan: IntelliJ IDEA & PyCharm Plugin Space (Concise Plan)

### Executive Overview & Domain Grounding

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework**. It injects concrete IDE integration patterns, JetBrains Platform SDK APIs, Program Structure Interface (PSI) tree analysis, ToolWindow orchestration, Model Context Protocol (MCP) agent interoperability, and dynamic tier-permission-aware Control Plane action button matrix required for:

1. **JetBrains Platform SDK & IntelliJ / PyCharm ToolWindow Control Plane**: Kotlin plugin with Gradle IntelliJ Platform tools, dockable JCEF living dashboard, dynamic tier-aware Control Plane panel, and background coroutine service.
2. **Dynamic Tier-Aware Action Matrix**: Real-time evaluation of `tenant_license.json` / `PERCIPIENCE_PLAN`, dynamically rendering Free (Gatekeeper/Audit/CI/CD), Team (+Worktrees/Agents/Drift), Business (+NBPack Layer Packaging/Gateway Provisioner), and Enterprise (+Swarm Triad/VPC/WORM Egress) action buttons.
3. **Program Structure Interface (PSI) Tree Analysis**: Multi-language AST symbol extraction (Python, Kotlin/Java, TypeScript) providing $60-85\%$ token reduction.
4. **In-Editor Annotators, Gutter Icons & Quick-Fix Intentions**: Real-time contract verification, line markers, and action triggers.
5. **Hermetic Threading & Read/Write Action Safety**: Strict EDT freedom ($<16\text{ms}$ latency) and background execution.
6. **Model Context Protocol (MCP) & Agent Interoperability (All Bundles)**: Natively provisioned `.claude/mcp.json` and `.claude/settings.json` across all plugin bundles (`free`, `team`, `business`, `enterprise`, and `universal`), providing transparent prompt compression (60-85%) and FinOps metering for Claude Code, Gemini CLI, Cursor, and terminal agents.
7. **Tier-Gated Workflow & Git Hook Bundling**: Each tier plugin JAR/ZIP embeds only the autonomous delivery workflows entitled to that tier (`percipience/workflows/`) plus the git pre-commit guardrail hook (`percipience/hooks/pre-commit.sh`) and its installer (`percipience/scripts/install_git_hook.sh`), mirroring the `CORE_TIER_RULES` engine gating so Free bundles the baseline CI/CD + IntelliJ delivery flows while Business/Enterprise additionally bundle packaging, SaaS, IoT, and enterprise SDLC flows.
8. **Offline Local-Filesystem Auto-Upgrade**: The plugin embeds a version manifest (`percipience/version.json`) and, on startup and on demand, scans local directories (`PERCIPIENCE_UPDATE_DIR`, `.nb/bundles`, `.nb/updates`, `~/.percipience/updates`) for a strictly newer, schema-compatible build. When found it upgrades the workspace runtime in place and records the applied version in `.nb/config/runtime_version.json` — no network access required.

```mermaid
graph TD
  subgraph JetBrains_IDE_Host["JetBrains IDE Host Runtime"]
    ToolWindow["Percipience ToolWindow (Dynamic Tier-Aware Buttons)"]
    Annotators["ExternalAnnotator & Gutter Markers"]
    ExecService["PercipienceExecutionService (Coroutines)"]
    PsiVisitor["PSI Multi-Language AST Pruner"]
    TermCustomizer["PercipienceTerminalCustomizer (MCP Hooks)"]
  end

  subgraph Local_Platform[".nb/ Platform System"]
    PlatformCli[".nb/bin/percipience"]
    PlatformLedger[".nb/context/ledger/context_ledger.yaml"]
    LicenseResolver[".nb/context/tenant_license.json"]
    ClaudeMcp[".claude/mcp.json & settings.json"]
  end

  subgraph External_Agents["AI Agent Ecosystem"]
    ClaudeDesktop["Claude Code / Desktop"]
    GeminiCLI["Gemini CLI / Terminal Agents"]
  end

  ToolWindow --> ExecService
  ToolWindow --> LicenseResolver
  Annotators --> PsiVisitor
  ExecService --> PlatformCli
  PlatformCli --> PlatformLedger
  TermCustomizer --> ClaudeMcp
  ClaudeDesktop & GeminiCLI --> ClaudeMcp
  ClaudeMcp --> PlatformCli
```

---

## 1. Domain-Specific Quad-Space Mapping

- `.claude/`: `mcp.json`, `settings.json` (MCP server endpoints, model tiering, rules, and agent registry).
- `.nb/context/contracts/`: `intellij_plugin_manifest_contract.json`, `psi_ast_bridge_contract.yaml`, `daemon_rpc_contract.json`.
- `.nb/context/rules/`: `jetbrains_platform_threading_rules.md`, `psi_read_lock_invariants.md`, `jcef_security_invariants.md`.
- `.nb/agentic/custom/agents/`: `agent_jetbrains_plugin_architect.yaml`, `agent_psi_ast_bridge_specialist.yaml`, `agent_intellij_ui_ux_engineer.yaml`.
- `workplace/modules/mod_intellij_plugin/`: Kotlin source code, Gradle build, dynamic tier Control Plane, and packaged offline assets.
- `user/outputs/`: Metrics, maturity report, and JCEF dashboard.

---

## 2. Dynamic Tier Action Matrix & CLI Governance

| Tier | Entitled Buttons & Features | Platform Tools Exposure | MCP Agent Interop |
| :--- | :--- | :--- | :---: |
| **Free Community** (`plan_free`) | 🚀 Bootstrap, 🚦 Gatekeeper, 🛡️ Merkle Audit, ▶ CI/CD, 🔍 Validate Layer, ⚡ Token Summary | Safe Gatekeeper Actions Only (Internal tools unexposed) | ✅ Included (.claude/mcp.json) |
| **Team Tier** (`plan_team`) | + 🌿 Worktrees, 🤖 Agent Registry, 🔄 Anti-Drift Check | Safe Gatekeeper Actions + Custom Agents | ✅ Included (.claude/mcp.json) |
| **Business Tier** (`plan_business`) | + 📦 Sealed NBPack Packaging, 🌐 Gateway Provisioner, 🧠 Cognitive Parity Report | Standard & Full Platform Tool APIs + Encrypted Packaging | ✅ Included (.claude/mcp.json) |
| **Enterprise Dedicated** (`plan_enterprise`) | + 🐝 Swarm Triad Orchestrator, 🔒 Private VPC Enclave, 📜 Immutable WORM Egress | Full Unrestricted Platform Tool APIs + Air-gapped VPC | ✅ Included (.claude/mcp.json) |

---

## 3. CLI, Multi-Tier Packaging & Layer Management

```bash
# Package standard universal layer bundle
./.nb/bin/percipience layer pack --plan .nb/plan/l1/intellij-pycharm-plugin/concise.md --output .nb/bundles/intellij_pycharm_plugin_domain.nbpack

# Package separate tier-specific plugin bundles for permission verification
./percipience package --target intellij --tier all

# Apply layer bundle
./.nb/bin/percipience layer apply --pack .nb/bundles/intellij_pycharm_plugin_domain.nbpack --in-memory-only
```

### 3.1 Tier-Gated Bundled Workflows & Git Hooks

`CommercialPackagerProvisioner.package_tier()` mirrors the `CORE_TIER_RULES` gating for autonomous workflows via a per-tier `allowed_workflows` entitlement set, and bundles git guardrail hooks:

| Tier | Bundled `workflows/` delivery flows | Bundled `hooks/` |
| :--- | :--- | :--- |
| **Free Community** (`plan_free`) | `basic_autonomous_cicd.yaml`, `intellij_pycharm_plugin_delivery_flow.yaml`, `agentic/workflows/*` (derivation + pr_gatekeeper) | `pre-commit.sh` + `scripts/install_git_hook.sh` |
| **Team** (`plan_team`) | + `vscode_plugin_delivery_flow.yaml` | `pre-commit.sh` + `scripts/install_git_hook.sh` |
| **Business** (`plan_business`) | + `commercial_packaging_provisioning_flow.yaml`, `saas_portal_delivery_flow.yaml`, `iot_mobile_delivery_flow.yaml` | `pre-commit.sh` + `scripts/install_git_hook.sh` |
| **Enterprise Dedicated** (`plan_enterprise`) | ALL delivery flows (incl. `enterprise_sdlc.yaml`) | `pre-commit.sh` + `scripts/install_git_hook.sh` |

These resources are provisioned into each plugin JAR/ZIP at `percipience/workflows/`, `percipience/hooks/`, and `percipience/scripts/`, and hydrated into the workspace by `WorkspaceBootstrapper.kt` (`.nb/agentic/custom/workflows/`, `.nb/git_hooks/pre-commit.sh`, `.nb/scripts/install_git_hook.sh`).

### 3.2 Offline Local-Filesystem Auto-Upgrade

The plugin embeds a version manifest at `percipience/version.json` (`manifest_schema`, `plugin_version`, `platform_version`, `tier`, `channel`). The native Rust engine (mirrored in Kotlin by `PluginUpdateChecker` / `PluginUpdateService`) discovers, selects, and applies updates entirely from the local file system:

| Step | Behaviour |
| :--- | :--- |
| **Discover** | Scans `PERCIPIENCE_UPDATE_DIR` → `.nb/bundles` → `.nb/updates` → `~/.percipience/updates` for staged dirs and `.jar`/`.zip` plugin archives (including the JetBrains `<plugin>/lib/<plugin>.jar` layout). |
| **Select** | Picks the highest `plugin_version` strictly greater than the installed version with a matching `manifest_schema`; incompatible/same/older candidates are ignored. |
| **Apply** | Materializes the candidate payload into `.nb/` (`core`, `bin`, `config`, `workflows`, `hooks`, `scripts`, `plan`) and writes the applied version to `.nb/config/runtime_version.json`. |

Startup runs the check automatically; the **Check for Percipience Updates** Control Plane action triggers it on demand. Set `PERCIPIENCE_AUTO_UPGRADE=1` to apply discovered upgrades without prompting. The full test suite validates manifest embedding, local discovery, schema-aware selection, and payload materialization (`test_21_offline_plugin_auto_upgrade`).

---

## 4. Visual Delivery Pipelines & Stage Handled Contracts Governance

The IntelliJ / PyCharm ToolWindow features an interactive multi-stage visual DAG pipeline and contract inspector in the **Agents & Flows** panel:
- **7 Automated Delivery Flows**: Visual inspection of `basic_autonomous_cicd.yaml`, `commercial_packaging_provisioning_flow.yaml`, `enterprise_sdlc.yaml`, `intellij_pycharm_plugin_delivery_flow.yaml`, `iot_mobile_delivery_flow.yaml`, `saas_portal_delivery_flow.yaml`, and `vscode_plugin_delivery_flow.yaml`.
- **Stage Progression DAG**: Displays stage order, dependencies, executors, and status.
- **Handled Contracts Table**: Direct mapping of every stage to its wire contracts (`.nb/context/contracts/*`), schema types (`yaml_schema`, `json_schema`, `openapi_spec`), verification actions, and cryptographic Merkle seal gates.
