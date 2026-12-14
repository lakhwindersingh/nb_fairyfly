---
capability_rating: "L1"
plan_type: "layerable_domain_plan"
plan_id: "domain_vscode_plugin"
name: "Visual Studio Code Extension, Language Server Protocol & Percipience Control Plane Space"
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
  node_version: ">= 18.0.0"
  package_manager: "npm / pnpm"
  vscode_engine: "^1.85.0"
  lsp_spec: "Language Server Protocol 3.17"
  dependency_specs: ["package.json"]
shared_infrastructure:
  - "Language Server Protocol (LSP 3.17) Invariant Validator"
  - "Control Plane Webview State Machine"
  - "Attested Multi-Agent Handover & Persistent Delivery Spooling"
  - "Tamper-Evident Merkle State Hash Chain (.nb/context/ledger/context_ledger.yaml)"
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

# Layerable Context Engineering Plan: Visual Studio Code Extension Space — Detailed Implementation Guide

### Executive Overview & Domain Grounding

<!-- Plan Co-Location Notice -->
> **Co-Located Agent Specifications**: Agent definitions for this plan are stored along-with the plan in [`.nb/agentic/custom/agents/`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/agentic/custom/agents/) and embedded directly in Section 3. In newly created projects where the `agentic/` directory does not yet exist, `./bin/percipience layer apply` automatically extracts and hydra-instantiates these files into `.nb/agentic/custom/agents/`.

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework** (`master/parent-master-plan/concise.md`). While the parent framework governs universal poly-module lifecycle orchestration, cryptographic Merkle state verification, AST token compression, and autonomous CI/CD, this domain layer injects concrete IDE integration patterns, VSCode Extension API protocols, Language Server Protocol (LSP 3.17) implementations, Webview UI orchestration, and dynamic tier-permission-aware Control Plane button governance required for:

1. **VSCode Extension API & VSIX Packaging Architecture**:
   - Modern TypeScript extension built with `esbuild` and packaged via `@vscode/vsce` across universal and tier-specific packages.
   - Custom Activity Bar container with collapsible `TreeDataProvider` views for Workflows (`workflowTreeProvider.ts`), Agent Registry (`agentTreeProvider.ts`), Wire Contracts, and Merkle Snapshots with live status badges.
   - Status bar items (`statusBarManager.ts`) indicating real-time tier status, Merkle chain continuity (`[✔ Merkle: Sealed]`), and real-time token FinOps savings.

2. **Dynamic Tier-Permission-Aware Control Plane Webview**:
   - Webview dashboard (`dashboardPanel.ts`) evaluating active licenses (`tenant_license.json`, `.percipience_license.json`, `PERCIPIENCE_PLAN`).
   - Dynamic button rendering mapping strictly to active entitlements across **Free Community**, **Team**, **Business**, and **Enterprise Dedicated** tiers, fully synchronized with the IntelliJ Control Plane action hierarchy.

3. **Language Server Protocol (LSP 3.17) Client-Server Subsystem**:
   - Dedicated Language Server running in a detached Node.js process via `vscode-languageclient/node` (`lspClient.ts`) and `vscode-languageserver/node` (`lspServer.ts`).
   - In-editor CodeLens triggers (`codeLensProvider.ts`) on wire contracts (`.nb/context/contracts/`) and workflow steps (`.nb/agentic/custom/workflows/`), allowing one-click execution.
   - Real-time diagnostic annotators (`diagnosticProvider.ts`) highlighting schema validation errors, breaking contract changes, or unanchored dependencies directly on editor lines.
   - Hover and auto-completion providers for agent references, recovery points, and rule invariants.

4. **Secure Webview Panel & Interactive Visualizer**:
   - Isolated Webview panels (`dashboardPanel.ts`) rendering live Merkle DAG block chains, interactive Mermaid diagrams, and living documentation.
   - Strict Content-Security-Policy (CSP) enforcement using nonce-based script injection and `webview.asWebviewUri()`.
   - UI consistency with the user's active VSCode theme (Light, Dark, High Contrast) via `@vscode/webview-ui-toolkit` and native CSS variables (`var(--vscode-editor-background)`).

5. **Non-Blocking IPC & Extension Host Performance**:
   - Clean separation of concerns between UI extension host and LSP background worker threads.
   - Fast JSON-RPC IPC over local socket streams or named pipes, keeping extension host latency $< 12\text{ms}$.

---

## 1. Domain-Specific Quad-Space Mapping

```
.
├── .nb/context/
│   ├── contracts/
│   │   ├── package_json_manifest_contract.json  # package.json contributes schema, activationEvents, commands
│   │   ├── lsp_protocol_contract.yaml           # Custom JSON-RPC methods between VSCode client and language server
│   │   └── webview_message_rpc_contract.json    # JSON-RPC contract for Webview <-> Extension Host postMessage
│   └── rules/
│       ├── webview_security_invariants.md       # Nonce generation, script-src 'nonce-*', localResourceRoots rules
│       ├── vscode_activation_invariants.md       # Lazy activation, onStartupFinished, and memory constraints
│       └── secret_storage_rules.md              # VSCode SecretStorage API for API keys and tokens
├── .nb/agentic/
│   └── custom/
│       ├── agents/
│       │   ├── agent_vscode_extension_architect.yaml      # Domain Expert: VSCode API, TypeScript, esbuild, vsce
│       │   ├── agent_lsp_language_features_specialist.yaml # Subagent: LSP 3.17, JSON-RPC, CodeLens & Diagnostics
│       │   └── agent_vscode_webview_ux_engineer.yaml       # Subagent: Webview panels, Mermaid renderer, Toolkit
│       └── workflows/
│           └── vscode_plugin_delivery_flow.yaml           # Manifest -> LSP -> Webview -> Packaging -> Verifier
├── workplace/
│   ├── docs/
│   │   ├── vscode_extension_architecture.md           # System C4 component topologies & module interfaces (Mermaid)
│   │   ├── vscode_extension_sequence.md               # End-to-end execution sequence flows (Mermaid)
│   │   ├── vscode_extension_data_flow.md              # Topological data flow & contract exchange DAGs (Mermaid)
│   │   ├── vscode_extension_entity_relation.md        # Entity-relationship & state transition models (Mermaid)
│   │   └── vscode_extension_contracts_registry.md     # Machine-readable contract registry & artifact handoff matrix
│   ├── modules/
│   │   └── mod_vscode_extension/
│   │       ├── package.json                           # VSCode extension manifest & configuration
│   │       ├── tsconfig.json                          # TypeScript compiler options
│   │       ├── esbuild.js                             # Multi-target bundle script (extension + server)
│   │       ├── src/
│   │       │   ├── extension.ts                       # Extension entrypoint, commands, views & status bar
│   │       │   ├── lsp/
│   │       │   │   ├── lspClient.ts                   # LanguageClient initialization and lifecycle
│   │       │   │   └── lspServer.ts                   # LanguageServer connection and JSON-RPC dispatch
│   │       │   ├── providers/
│   │       │   │   ├── agentTreeProvider.ts           # TreeDataProvider for Agent Registry
│   │       │   │   ├── workflowTreeProvider.ts        # TreeDataProvider for Workflows & DAGs
│   │       │   │   ├── codeLensProvider.ts            # In-editor CodeLens triggers for contracts
│   │       │   │   └── diagnosticProvider.ts          # YAML/JSON schema validation diagnostics
│   │       │   ├── statusbar/
│   │       │   │   └── statusBarManager.ts            # Status bar item controllers (Merkle, Tier & Token FinOps)
│   │       │   └── webview/
│   │       │       └── dashboardPanel.ts              # Dynamic tier-aware Webview panel provider & actions
│   │       └── test/                                  # Suite of vscode-test and mocha verification suites
│   └── templates/bridge/
│       ├── mock_vscode_ipc_host.py                    # IPC emulator simulating VSCode Extension Host RPC calls
│       └── virtual_lsp_fixture.py                     # Synthetic LSP client fixture for headless CI verification
└── user/
    ├── inputs/
    │   ├── vscode_extension_config.yaml               # Target VSCode engine ranges (^1.85.0 - ^1.99.0)
    │   └── webview_theme_tokens.json                  # Theme styling tokens for custom webview components
    ├── hitl/
    │   └── poisoning_quarantine.md                    # Quarantined extension bundles or broken LSP schemas
    └── outputs/
        ├── dashboard/
        │   └── index.html                             # Webview rendered living dashboard & Merkle state viewer
        ├── vscode_extension_metrics.json              # LSP request latency, memory usage & VSIX bundle size
        └── context_maturity_report.md                 # 6-dimensional context scorecard with VSCode audit
```

---

## 2. Wire Contracts & Safety Invariants (`.nb/context/contracts/`, `.nb/context/rules/`)

### 2.1. VSCode Package Manifest Contract (`.nb/context/contracts/package_json_manifest_contract.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "VSCodePackageManifestContract",
  "type": "object",
  "required": ["name", "displayName", "version", "publisher", "engines", "categories", "contributes"],
  "properties": {
    "name": { "type": "string", "pattern": "^[a-z0-9-]+$", "example": "percipience-vscode" },
    "displayName": { "type": "string", "example": "Percipience Context Engineering OS" },
    "version": { "type": "string", "pattern": "^[0-9]+\\.[0-9]+\\.[0-9]+$" },
    "publisher": { "type": "string", "example": "neutronbinary" },
    "engines": {
      "type": "object",
      "required": ["vscode"],
      "properties": {
        "vscode": { "type": "string", "example": "^1.85.0" }
      }
    },
    "contributes": {
      "type": "object",
      "required": ["viewsContainers", "views", "commands", "menus"],
      "properties": {
        "viewsContainers": { "type": "object" },
        "views": { "type": "object" },
        "commands": { "type": "array" },
        "menus": { "type": "object" }
      }
    }
  }
}
```

### 2.2. LSP Protocol Contract (`.nb/context/contracts/lsp_protocol_contract.yaml`)
```yaml
schema_version: "2.0.0"
contract_id: "lsp_protocol_contract"
protocol_version: "3.17"
custom_methods:
  - method: "percipience/validateContract"
    params:
      contractUri: "string"
      schemaType: "yaml | json"
    result:
      isValid: "boolean"
      diagnostics: "Diagnostic[]"
  - method: "percipience/queryTokenSavings"
    params:
      documentUri: "string"
    result:
      rawTokens: "number"
      prunedTokens: "number"
      savingsRatio: "number"
performance_targets:
  p95_diagnostics_latency_ms: 45
  max_server_memory_mb: 256
```

### 2.3. Webview Content Security Policy Invariants (`.nb/context/rules/webview_security_invariants.md`)
```markdown
# VSCode Webview Content Security Policy Invariants

1. **Mandatory Cryptographic Nonce Injection**:
   - Every `<script>` tag rendered within the Webview HTML MUST contain a cryptographically secure 32-character random nonce (`crypto.randomBytes(16).toString('base64')`).
   - Hardcoded, predictable, or omitted nonces trigger immediate PR Gatekeeper rejection.

2. **Strict Script & Resource Directives**:
   - `default-src 'none'`: All unexplicit sources are blocked.
   - `script-src 'nonce-${nonce}'`: Inline scripts without valid nonces and external remote scripts are forbidden.
   - `style-src ${webview.asWebviewUri(styleUri)} 'unsafe-inline'`: Styles must load from local bundle URIs.
   - `img-src ${webview.asWebviewUri(imageUri)} https: data:`: Images restricted to local asset roots or HTTPS.

3. **Restricted Local Resource Roots**:
   - `localResourceRoots` configuration in `WebviewPanelOptions` MUST strictly restrict filesystem access to `context.extensionUri` and `workspaceRoot/user/outputs/dashboard/`.
```

---

## 3. Specialized Domain Subagents & Workflows (`.nb/agentic/custom/`)

### 3.1. `.nb/agentic/custom/agents/agent_vscode_extension_architect.yaml`
- **Role**: VSCode Extension API, TypeScript, esbuild Bundler & VSIX Packaging Auditor
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_vscode_arch_01`
- **Module Scope**: `workplace/modules/mod_vscode_extension/`

### 3.2. `.nb/agentic/custom/agents/agent_lsp_language_features_specialist.yaml`
- **Role**: LSP 3.17 Protocol Implementation, JSON-RPC, CodeLens & Diagnostic Annotations
- **Model Tier**: `Tier_B` (`claude-3-5-haiku / flash`, `gemini-2.0-flash`, `gpt-4o-mini`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_lsp_spec_01`
- **Module Scope**: `workplace/modules/mod_vscode_extension/src/lsp/`, `workplace/modules/mod_vscode_extension/src/providers/`

### 3.3. `.nb/agentic/custom/agents/agent_vscode_webview_ux_engineer.yaml`
- **Role**: Webview Panel UI, Nonce CSP Security, Mermaid Graph Renderer & Dynamic Action Buttons
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_vscode_ui_01`
- **Module Scope**: `workplace/modules/mod_vscode_extension/src/webview/`, `user/outputs/dashboard/`

---

## 4. Virtual End-to-End Emulation Bridge & Dynamic Webview Control Plane

```mermaid
sequenceDiagram
  autonumber
  participant Dev as Developer in VSCode
  participant Host as VSCode Extension Host (extension.ts)
  participant LSP as Language Server (lspServer.ts)
  participant Webview as Webview Panel (dashboardPanel.ts)
  participant Daemon as Percipience CLI (bin/percipience)
  participant Ledger as Merkle Chain (.nb/context/ledger)

  Note over Dev,LSP: 1. In-Editor Contract Validation & CodeLens
  Dev->>Host: Open workplace/docs/vscode_extension_architecture.md
  Host->>LSP: textDocument/didOpen
  LSP->>LSP: Parse contract links & compute CodeLens
  LSP-->>Host: Provide CodeLens: [▶ Validate Contract Schemas]
  Dev->>Host: Click CodeLens: "Validate Contract Schemas"
  Host->>LSP: percipience/validateContract
  LSP-->>Host: Return Diagnostic [✔ Schemas Valid (0 errors)]

  Note over Dev,Webview: 2. Tier-Aware Webview Panel & Control Plane Action Triggering
  Dev->>Host: Run Command: "Percipience: Open Control Plane"
  Host->>Webview: Create WebviewPanel with strict CSP Nonce & Tier Entitlements
  Webview-->>Dev: Display Dynamic Buttons (Bootstrap, Gatekeeper, Merkle Audit, Worktrees, NBPack)
  Dev->>Webview: Click: "🚦 Run PR Gatekeeper"
  Webview->>Host: postMessage({ command: 'execute_action', action: 'gate' })
  Host->>Daemon: Execute: ./.nb/bin/percipience gate
  Daemon->>Ledger: Verify SHA-256 block chain
  Daemon-->>Host: Return Gatekeeper verification status
  Host-->>Dev: Show Information Message: "PR Gatekeeper Passed Successfully"

  Note over Dev,Host: 3. Real-Time Status Bar FinOps & Tier Telemetry
  Host->>Daemon: Poll token metrics
  Daemon-->>Host: Return (Raw: 124k, Pruned: 38k, Savings: 69.3%)
  Host-->>Dev: Update Status Bar: [$(zap) Percipience (Community): 69.3% Saved | $(shield) Merkle: OK]
```

### 4.7. Synced Dynamic Action Button Matrix (VSCode & IntelliJ)

| Control Plane Action | VSCode Command / Webview Action | Free Community | Team Tier | Business Tier | Enterprise Dedicated |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Bootstrap Workspace** | `percipience.bootstrap` | ✅ | ✅ | ✅ | ✅ |
| **Run PR Gatekeeper** | `percipience.gate` | ✅ | ✅ | ✅ | ✅ |
| **Verify Merkle Chain** | `percipience.audit` | ✅ | ✅ | ✅ | ✅ |
| **Autonomous CI/CD** | `percipience.cicdRun` | ✅ | ✅ | ✅ | ✅ |
| **Validate Layered Context** | `percipience.validate` | ✅ | ✅ | ✅ | ✅ |
| **Token Savings Summary** | `percipience.tokenSummary` | ✅ | ✅ | ✅ | ✅ |
| **Manage Worktrees** | `percipience.worktreeList` | ❌ | ✅ | ✅ | ✅ |
| **Specialist Agents Registry**| `percipience.agentList` | ❌ | ✅ | ✅ | ✅ |
| **Anti-Drift Parity Check** | `percipience.driftCheck` | ❌ | ✅ | ✅ | ✅ |
| **Package Sealed NBPack** | `percipience.layerPack` | ❌ | ❌ | ✅ | ✅ |
| **Gateway Provisioner** | `percipience.provision` | ❌ | ❌ | ✅ | ✅ |
| **Cognitive Parity Report** | `percipience.driftReport` | ❌ | ❌ | ✅ | ✅ |
| **Swarm Triad Orchestrator** | `percipience.swarmAudit` | ❌ | ❌ | ❌ | ✅ |
| **Private VPC Enclave Sync**| `percipience.vpcSync` | ❌ | ❌ | ❌ | ✅ |
| **Immutable WORM Egress** | `percipience.egressList` | ❌ | ❌ | ❌ | ✅ |

---

## 5. Domain-Specific Surgical Rollback & Poisoning Defense

```mermaid
sequenceDiagram
  autonumber
  participant Agent as agent_lsp_language_features_specialist
  participant WT as Ephemeral Worktree (.nb/workspaces/mod_vscode_extension)
  participant Gate as Percipience Gatekeeper (Stage 3 & 4)
  participant Sentinel as CSP & Threading Sentinel
  participant Ledger as Context Ledger (.nb/context/ledger)

  Agent->>WT: Introduce un-nonced inline script inside Webview HTML generator
  WT->>Gate: Submit PR increment
  Gate->>Sentinel: Run Webview CSP Auditor & Static AST Analyzer
  Sentinel-->>Gate: DETECTED - CSPViolation: Inline <script> tag detected without cryptographic nonce attribute!
  Gate->>Sentinel: Trigger Surgical Rollback for mod_vscode_extension
  Sentinel->>WT: Reset mod_vscode_extension to RP_VSCODE_PREV
  Sentinel->>Ledger: Record quarantine event in user/hitl/poisoning_quarantine.md
  Sentinel->>Ledger: Seal Merkle Block RP_POISON_ROLLBACK_VSCODE
  Gate-->>Agent: Reject PR with security trace and mandate nonce generation pattern
```

---

## 6. Encrypted Packaging, Layer Consumption & Separate Tier VSIX Bundles

### 6.1. Compiling the Sealed Domain Bundle
```bash
./bin/percipience layer pack \
  --plan .nb/plan/l1/vscode-plugin/concise.md \
  --output .nb/bundles/vscode_plugin_domain.nbpack \
  --include-spaces .nb/context/contracts,.nb/context/rules,.nb/agentic/custom
```

### 6.2. Consuming the Encrypted Bundle in Target Repository
```bash
./bin/percipience layer apply \
  --pack .nb/bundles/vscode_plugin_domain.nbpack \
  --in-memory-only \
  --mode multi_module
```

### 6.3. Separate Multi-Tier VSIX Bundles for Permission Verification
The native packager (`./percipience package --target vscode`) generates dedicated tier-aware VSIX distributions in `.nb/bundles/`:
- `percipience-vscode-extension-free-1.0.0.vsix`: Community edition with gatekeeper-only surface.
- `percipience-vscode-extension-team-1.0.0.vsix`: Team edition with worktrees and custom agent registry.
- `percipience-vscode-extension-business-1.0.0.vsix`: Business edition with sealed `.nbpack` compiler and gateway provisioner.
- `percipience-vscode-extension-enterprise-1.0.0.vsix`: Enterprise edition with full private VPC and swarm orchestrator.
- `percipience-vscode-extension-1.0.0.vsix`: Universal distribution defaulting to workspace license.

## 7. Visual Delivery Pipelines & Stage Handled Contracts Governance

### 7.1. Hierarchical Pipeline Tree View (`WorkflowTreeProvider.ts`)
- Implements a 3-level hierarchical TreeDataProvider registered in the Percipience Activity Bar:
  - **Level 1 (Pipelines)**: All 7 delivery flows (`basic_autonomous_cicd`, `commercial_packaging_provisioning_flow`, `enterprise_sdlc`, `intellij_pycharm_plugin_delivery_flow`, `iot_mobile_delivery_flow`, `saas_portal_delivery_flow`, `vscode_plugin_delivery_flow`).
  - **Level 2 (Stages)**: Detailed breakdown of each stage, executor, dependencies, and handled contract count.
  - **Level 3 (Handled Contracts)**: Concrete wire contract items (`.nb/context/contracts/*`), displaying schema type, gate action, description, and click-to-open schema navigation.

### 7.2. Webview Control Plane Pipeline DAG Cards (`DashboardPanel.ts`)
- Features interactive visual DAG workflow cards in the Control Plane webview with stage-to-stage arrow progression (`[Stage 1] ➔ [Stage 2] ➔ ...`), executor badges, and clickable contract chips with theme-synchronized styling.
