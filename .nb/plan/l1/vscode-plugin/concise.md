---
plan_type: "layerable_domain_plan"
plan_id: "domain_vscode_plugin"
name: "Visual Studio Code Extension, Language Server Protocol & Percipience Control Plane Space"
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
    capabilities: [activity_bar_navigation_status_bar_finops_meters, in_editor_codelens_triggers_on_contracts_workflows, language_server_protocol_client_server_subsystem, secure_webview_panel_interactive_visualizer, vscode_extension_api_vsix_packaging_architecture]
    specs: [.nb/context/contracts/lsp_percipience_bridge.yaml, .nb/context/contracts/vscode_telemetry_schema.json, .nb/context/rules/ide_boundary_invariants.md, .nb/context/rules/zero_trust_sandbox_rules.md]
---

# Layerable Context Engineering Plan: Visual Studio Code Extension Space (Concise Plan)

### Executive Overview & Domain Grounding

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework**. It injects concrete IDE integration patterns, VSCode Extension API protocols, Language Server Protocol (LSP 3.17) implementations, Webview UI orchestration, and dynamic tier-permission-aware Control Plane button governance required for:

1. **VSCode Extension API & Dynamic Tier-Aware VSIX Packaging**: TypeScript extension built with `esbuild`, Activity Bar tree views (`agentTreeProvider.ts`, `workflowTreeProvider.ts`), dynamic tier-aware Control Plane Webview, and status bar telemetry (`statusBarManager.ts`).
2. **Dynamic Tier Action Matrix**: Real-time evaluation of `tenant_license.json` / `PERCIPIENCE_PLAN`, dynamically rendering Free (Gatekeeper/Audit/CI/CD), Team (+Worktrees/Agents/Drift), Business (+NBPack Layer Packaging/Gateway Provisioner), and Enterprise (+Swarm Triad/VPC/WORM Egress) action buttons, synced with IntelliJ.
3. **Language Server Protocol (LSP 3.17) Client-Server Subsystem**: Detached Node.js language server (`lspServer.ts`, `lspClient.ts`) with in-editor CodeLens triggers (`codeLensProvider.ts`), contract validation, and real-time diagnostic annotators (`diagnosticProvider.ts`).
4. **Secure Webview Panel & Interactive Visualizer**: Nonce-based CSP protected visualizer (`dashboardPanel.ts`) matching active VSCode themes.

```mermaid
graph TD
  subgraph VSCode_Extension_Host["VSCode Extension Host Process"]
    ActivityBar["Activity Bar TreeDataProvider"]
    CodeLens["In-Editor CodeLens Providers"]
    StatusBar["Status Bar Merkle, Tier & Token Monitors"]
    LspClient["LSP 3.17 Client Layer"]
    WebviewPanel["Dynamic Tier-Aware Webview Panel"]
  end

  subgraph Detached_LSP_Server["Detached Node.js LSP Server"]
    LspServer["vscode-languageserver/node (lspServer.ts)"]
  end

  subgraph Local_Platform[".nb/ Platform System"]
    PlatformCli[".nb/bin/percipience"]
    LedgerFile[".nb/context/ledger/context_ledger.yaml"]
    LicenseFile[".nb/context/tenant_license.json"]
  end

  LspClient <-->|JSON-RPC via stdio| LspServer
  ActivityBar --> PlatformCli
  WebviewPanel --> PlatformCli
  WebviewPanel --> LicenseFile
  PlatformCli --> LedgerFile
```

---

## 1. Domain-Specific Quad-Space Mapping

- `.nb/context/contracts/`: `package_json_manifest_contract.json`, `lsp_protocol_contract.yaml`, `webview_message_rpc_contract.json`
- `.nb/context/rules/`: `webview_security_invariants.md`, `vscode_activation_invariants.md`, `secret_storage_rules.md`
- `.nb/agentic/custom/agents/`: `agent_vscode_extension_architect.yaml`, `agent_lsp_language_features_specialist.yaml`, `agent_vscode_webview_ux_engineer.yaml`
- `workplace/modules/mod_vscode_extension/`: TypeScript extension, language server, dynamic Webview dashboard, and multi-tier VSIX bundles.
- `user/outputs/`: Status telemetry and Webview dashboard feeds.

---

## 2. Dynamic Tier Action Matrix & CLI Governance

| Tier | Entitled Buttons & Features | Platform Tools Exposure |
| :--- | :--- | :--- |
| **Free Community** (`plan_free`) | 🚀 Bootstrap, 🚦 Gatekeeper, 🛡️ Merkle Audit, ▶ CI/CD, 🔍 Validate Layer, ⚡ Token Summary | Safe Gatekeeper Actions Only (Internal tools unexposed) |
| **Team Tier** (`plan_team`) | + 🌿 Worktrees, 🤖 Agent Registry, 🔄 Anti-Drift Check | Safe Gatekeeper Actions + Custom Agents |
| **Business Tier** (`plan_business`) | + 📦 Sealed NBPack Packaging, 🌐 Gateway Provisioner, 🧠 Cognitive Parity Report | Standard & Full Platform Tool APIs + Encrypted Packaging |
| **Enterprise Dedicated** (`plan_enterprise`) | + 🐝 Swarm Triad Orchestrator, 🔒 Private VPC Enclave, 📜 Immutable WORM Egress | Full Unrestricted Platform Tool APIs + Air-gapped VPC |

---

## 3. CLI, Multi-Tier Packaging & Layer Management

```bash
# Package standard universal layer bundle
./.nb/bin/percipience layer pack --plan .nb/plan/l1/vscode-plugin/concise.md --output .nb/bundles/vscode_plugin_domain.nbpack

# Package separate tier-specific VSIX extension bundles for permission verification
./percipience package --target vscode --tier all

# Apply layer bundle
./.nb/bin/percipience layer apply --pack .nb/bundles/vscode_plugin_domain.nbpack --in-memory-only
```

## 4. Visual Delivery Pipelines & Stage Handled Contracts Governance

- **Hierarchical Tree View**: `WorkflowTreeProvider.ts` renders all 7 delivery pipelines, expanding into stages and concrete handled wire contracts (`.nb/context/contracts/*`) with click-to-open contract file navigation.
- **Webview Pipeline Inspector**: `DashboardPanel.ts` provides visual DAG workflow cards detailing stage order, executors, and handled contract badges.
