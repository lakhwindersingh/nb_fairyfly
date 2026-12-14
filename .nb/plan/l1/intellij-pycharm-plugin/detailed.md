---
capability_rating: "L1"
plan_type: "layerable_domain_plan"
plan_id: "domain_intellij_pycharm_plugin"
name: "IntelliJ IDEA & PyCharm IDE Plugin, PSI AST Analysis & Percipience Control Plane Space"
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
  jdk_version: ">= 17"
  gradle_version: ">= 8.5"
  intellij_platform: ">= 2024.1"
  plugin_framework: "IntelliJ Platform Plugin SDK / Kotlin 1.9+"
  dependency_specs: ["build.gradle.kts", "settings.gradle.kts"]
shared_infrastructure:
  - "IntelliJ PSI AST Analysis & Token Pruning Engine"
  - "Asynchronous CLI Execution Service (.nb/bin/percipience)"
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
    capabilities: [coroutine_based_background_cli_execution_service, dynamic_tier_aware_control_plane_action_button_matrix, in_editor_annotators_gutter_icons_quick_fix_intentions, jcef_chromium_embedded_living_visualizer, jetbrains_platform_sdk_toolwindow_control_plane, model_context_protocol_interoperability_across_all_bundles, offline_local_filesystem_plugin_auto_upgrade, program_structure_interface_multi_language_ast_pruning, tier_gated_autonomous_delivery_workflow_git_hook_bundling]
    specs: [.nb/context/contracts/jetbrains_air_ide_bridge.yaml, .nb/context/contracts/psi_ast_telemetry_schema.json, .nb/context/rules/psi_threading_invariants.md, .nb/context/rules/zero_trust_sandbox_rules.md]
---

# Layerable Context Engineering Plan: IntelliJ IDEA & PyCharm Plugin Space — Detailed Implementation Guide

### Executive Overview & Domain Grounding

<!-- Plan Co-Location Notice -->
> **Co-Located Agent Specifications**: Agent definitions for this plan are stored along-with the plan in [`.nb/agentic/custom/agents/`](file:///Users/lakhwinder/PycharmProjects/nb_fairyfly/.nb/agentic/custom/agents/) and embedded directly in Section 3. In newly created projects where the `agentic/` directory does not yet exist, `./bin/percipience layer apply` automatically extracts and hydra-instantiates these files into `.nb/agentic/custom/agents/`.

This document is a **Layerable Domain-Specific Context Engineering Plan** designed to overlay onto the generic **Parent Master Context Engineering Framework** (`master/parent-master-plan/concise.md`). While the parent framework governs universal poly-module lifecycle orchestration, cryptographic Merkle state verification, AST token compression, and autonomous CI/CD, this domain layer injects concrete IDE integration patterns, JetBrains Platform SDK APIs, Program Structure Interface (PSI) tree analysis, ToolWindow orchestration, Model Context Protocol (MCP) agent interoperability, and tier-permission-aware Control Plane button governance required for:

1. **JetBrains Platform SDK & IntelliJ / PyCharm ToolWindow Control Plane**:
   - Modern Kotlin-based plugin built with Gradle IntelliJ Plugin (`org.jetbrains.intellij.platform`).
   - Integrated dockable `ToolWindow` ("Percipience OS") offering dynamic, tier-governed Control Plane action buttons, live Merkle DAG chain visualization, workflow execution status, AST token FinOps meters, and living documentation viewer (JCEF / Java Chromium Embedded Framework).
   - Project-level background services (`ProjectService`) maintaining synchronized state with the local Percipience daemon via non-blocking Kotlin Coroutines (`Dispatchers.Default` and `Dispatchers.EDT`).

2. **Dynamic Tier-Permission-Aware Control Plane UI & Tooling Isolation**:
   - Dynamic tier resolution evaluating workspace licenses (`tenant_license.json`, `.percipience_license.json`), context ledger, and environment (`PERCIPIENCE_PLAN`).
   - Granular Control Plane button rendering mapping strictly to active entitlements across **Free Community**, **Team**, **Business**, and **Enterprise Dedicated** tiers.
   - Enforcing strict platform tools exposure boundaries: Free Tier exposes exclusively safe gatekeeper actions while paid tiers expose raw tool suites and encrypted `.nbpack` compilers.

3. **Program Structure Interface (PSI) Tree Analysis & Real-Time AST Token Optimization**:
   - Deep PSI inspection for multi-language workspaces (Python via `PyFile`/`PyClass`/`PyFunction`, Kotlin/Java via `PsiClass`/`PsiMethod`, TypeScript/JavaScript).
   - Real-time token calculation engine diffing raw source vs. AST-pruned interfaces ($60-85\%$ token reduction).
   - Pre-prompt AST pruning inspection popup allowing developers to visually inspect and verify stripped function bodies before dispatching prompts to LLM agents.

4. **In-Editor Annotators, Gutter Icons & Quick-Fix Intentions**:
   - `ExternalAnnotator` and `LocalInspectionTool` verifying active wire contracts (`.nb/context/contracts/`) against calling code in real time.
   - Editor gutter icons highlighting active workflow steps, live Merkle recovery points, and verified test assertions.
   - Quick-fix intention actions (`Alt+Enter` / `Option+Return`) triggering automatic wire contract re-synchronization, AST living doc synthesis, and PR gate checks.

5. **Hermetic Threading & Read/Write Action Safety**:
   - Strict adherence to JetBrains Platform threading models (`ReadAction`, `WriteAction`, `ProgressIndicator`, `runBackgroundableTask`).
   - Non-blocking daemon communication over local UNIX domain sockets or IPC loopback bridges, avoiding UI freezes (EDT latency $< 16\text{ms}$).

6. **Terminal-Mode Autonomous Agent Integration & Model Context Protocol (MCP)**:
   - Deep integration with terminal-based autonomous AI agents (Claude Code, Gemini CLI, Cursor, Windsurf, Aider) executing inside the embedded IDE terminal tool window.
   - Transparent interception & environment variable injection (`PERCIPIENCE_TERMINAL_MODE=1`, `PERCIPIENCE_AST_COMPRESSION=1`) via `PercipienceTerminalCustomizer`.
   - Automated provisioning of `.claude/mcp.json` and `.claude/settings.json` across all distribution bundles (`free`, `team`, `business`, `enterprise`, and `universal`) ensuring immediate out-of-the-box agent interoperability.
   - Real-time token metering and gross USD spend tracking recorded directly into the cryptographic `token_savings_ledger.yaml`.

---

## 1. Domain-Specific Quad-Space Mapping

```
.
├── .claude/
│   ├── mcp.json                                     # Model Context Protocol server configuration for Claude
│   └── settings.json                                # Claude agent settings, model routing & context rule map
├── .nb/context/
│   ├── contracts/
│   │   ├── intellij_plugin_manifest_contract.json  # plugin.xml contributes schema, actions, toolWindows
│   │   ├── psi_ast_bridge_contract.yaml            # PSI traversal nodes & language AST mapping rules
│   │   └── daemon_rpc_contract.json                # JSON-RPC IPC contract between IDE and daemon
│   └── rules/
│       ├── jetbrains_platform_threading_rules.md   # EDT vs. Background coroutine dispatch rules
│       ├── psi_read_lock_invariants.md             # ReadAction requirements for PSI tree traversal
│       └── jcef_security_invariants.md             # Content-Security-Policy & origin sandboxing
├── .nb/agentic/
│   └── custom/
│       ├── agents/
│       │   ├── agent_jetbrains_plugin_architect.yaml      # Domain Expert: Kotlin, Gradle, Plugin SDK
│       │   ├── agent_psi_ast_bridge_specialist.yaml       # Subagent: PSI visitor, AST pruning
│       │   └── agent_intellij_ui_ux_engineer.yaml         # Subagent: Swing/JCEF ToolWindow UI
│       └── workflows/
│           └── intellij_pycharm_plugin_delivery_flow.yaml # Build -> PSI Test -> ToolWindow -> Package
├── .nb/git_hooks/
│   └── pre-commit.sh                                # Strict Merkle/parity guardrail (bundled per tier)
├── .nb/scripts/
│   └── install_git_hook.sh                          # One-command pre-commit hook installer (bundled per tier)
├── workplace/
│   ├── docs/
│   │   ├── intellij_pycharm_plugin_architecture.md        # System C4 component topologies & module interfaces (Mermaid)
│   │   ├── intellij_pycharm_plugin_sequence.md            # End-to-end execution sequence flows (Mermaid)
│   │   ├── intellij_pycharm_plugin_data_flow.md           # Topological data flow & contract exchange DAGs (Mermaid)
│   │   ├── intellij_pycharm_plugin_entity_relation.md     # Entity-relationship & state transition models (Mermaid)
│   │   └── intellij_pycharm_plugin_contracts_registry.md  # Machine-readable contract registry & artifact handoff matrix
│   ├── modules/
│   │   └── mod_intellij_plugin/
│   │       ├── build.gradle.kts                           # Gradle IntelliJ Platform plugin configuration
│   │       ├── package_plugin.py                          # Multi-tier JAR, ZIP & .nbpack packaging script
│   │       ├── PLUGIN_USER_GUIDE.md                       # Comprehensive guide and tier matrix
│   │       ├── src/main/
│   │       │   ├── kotlin/com/neutronbinary/percipience/
│   │       │   │   ├── PercipienceIcons.kt                # Custom SVG icons and UI assets
│   │       │   │   ├── bootstrap/
│   │       │   │   │   ├── PercipienceProjectStartupActivity.kt # Startup prompt for unconfigured workspaces
│   │       │   │   │   └── WorkspaceBootstrapper.kt       # Offline Quad-Space scaffolding & Claude MCP extraction
│   │       │   │   ├── actions/
│   │       │   │   │   ├── BootstrapWorkspaceAction.kt    # Manual Tools menu trigger for bootstrap
│   │       │   │   │   ├── InspectAstPruningAction.kt     # In-editor Shift+Alt+P AST inspection
│   │       │   │   │   └── InspectSandboxPermissionsAction.kt # Tools menu trigger for permissions
│   │       │   │   ├── annotators/
│   │       │   │   │   └── ContractInspectionAnnotator.kt # Editor line markers for wire contracts
│   │       │   │   ├── intentions/
│   │       │   │   │   └── SyncWireContractIntention.kt   # Alt+Enter quick-fix for schema drift
│   │       │   │   ├── ledger/
│   │       │   │   │   └── WorkspaceLedgerReader.kt       # Real-time reader for FinOps, Merkle & TierInfo
│   │       │   │   ├── psi/
│   │       │   │   │   └── PsiAstBridge.kt                # Multi-language PSI AST pruning engine
│   │       │   │   ├── security/
│   │       │   │   │   └── SandboxPermissionBroker.kt     # Cross-plugin LLM access control & token enforcement
│   │       │   │   ├── services/
│   │       │   │   │   ├── PercipienceExecutionService.kt # Non-blocking CLI process execution
│   │       │   │   │   └── PercipienceProjectService.kt   # State synchronization background service
│   │       │   │   ├── statusbar/
│   │       │   │   │   └── PercipienceStatusBarWidgetFactory.kt # Dynamic tier-aware status bar widget
│   │       │   │   ├── terminal/
│   │       │   │   │   └── PercipienceTerminalCustomizer.kt # Terminal agent AST compression & shell hooks
│   │       │   │   └── toolwindow/
│   │       │   │       └── PercipienceToolWindowFactory.kt # Dynamic tier-aware 6-tab Control Plane UI
│   │       │   └── resources/
│   │       │       ├── META-INF/
│   │       │       │   └── plugin.xml                         # Plugin descriptor & extension points
│   │       │       └── percipience/                           # Embedded offline platform runtime
│   │       └── src/test/kotlin/                               # LightPlatformTestCase & fixtures
│   └── templates/bridge/
│       ├── mock_jetbrains_daemon.py                           # Loopback JSON-RPC server simulating IntelliJ actions
│       └── virtual_psi_fixture.py                             # Synthetic PSI tree generator for offline CI validation
└── user/
    ├── inputs/
    │   ├── intellij_plugin_config.yaml                        # Target IDE versions & feature flags
    │   └── ui_theme_tokens.json                               # Dark/Light theme colors and typography
    ├── hitl/
    │   └── poisoning_quarantine.md                            # Quarantined plugin bytecode or invalid PSI transforms
    └── outputs/
        ├── dashboard/index.html                               # JCEF rendered living dashboard & Merkle state viewer
        ├── intellij_plugin_metrics.json                       # PSI parse throughput, EDT frame time, token savings
        └── context_maturity_report.md                         # 6-dimensional context scorecard with IDE plugin audit
```

---

## 2. Wire Contracts & Safety Invariants (`.nb/context/contracts/`, `.nb/context/rules/`)

### 2.1. IntelliJ Plugin Manifest Contract (`.nb/context/contracts/intellij_plugin_manifest_contract.json`)
```json
{
  "$schema": "http://json-schema.org/draft-07/schema#",
  "title": "IntelliJPluginManifestContract",
  "type": "object",
  "required": ["plugin_id", "plugin_name", "version", "since_build", "dependencies", "extension_points"],
  "properties": {
    "plugin_id": { "type": "string", "pattern": "^[a-z0-9.]+$", "example": "com.neutronbinary.percipience" },
    "plugin_name": { "type": "string", "example": "Percipience Context Engineering OS" },
    "version": { "type": "string", "pattern": "^[0-9]+\\.[0-9]+\\.[0-9]+$" },
    "since_build": { "type": "string", "example": "241.0" },
    "until_build": { "type": "string", "example": "262.*" },
    "dependencies": {
      "type": "array",
      "items": { "type": "string" },
      "uniqueItems": true
    },
    "extension_points": {
      "type": "object",
      "required": ["toolWindow", "externalAnnotator", "inspectionTool"],
      "properties": {
        "toolWindow": { "type": "string" },
        "externalAnnotator": { "type": "string" },
        "inspectionTool": { "type": "string" }
      }
    }
  }
}
```

### 2.2. PSI AST Bridge Contract (`.nb/context/contracts/psi_ast_bridge_contract.yaml`)
```yaml
schema_version: "2.0.0"
contract_id: "psi_ast_bridge_contract"
supported_languages:
  - id: "python"
    psi_root: "com.jetbrains.python.psi.PyFile"
    prunable_elements: ["PyFunction", "PyClass", "PyDocStringExpression"]
  - id: "kotlin"
    psi_root: "org.jetbrains.kotlin.psi.KtFile"
    prunable_elements: ["KtNamedFunction", "KtClass", "KtProperty"]
  - id: "java"
    psi_root: "com.intellij.psi.PsiJavaFile"
    prunable_elements: ["PsiMethod", "PsiClass"]
performance_targets:
  max_psi_traversal_ms: 35
  max_memory_per_file_kb: 512
  min_token_reduction_ratio: 0.60
```

### 2.3. JetBrains Platform Threading & PSI Invariants (`.nb/context/rules/jetbrains_platform_threading_rules.md`)
```markdown
# JetBrains Platform Threading & PSI Invariants

1. **Absolute Event Dispatch Thread (EDT) Freedom**:
   - Network requests, JSON-RPC IPC calls, and heavy AST token calculations MUST NEVER run on the EDT.
   - All external execution must use Kotlin Coroutines (`withContext(Dispatchers.Default)`) or `ProgressManager.getInstance().run(Task.Backgroundable)`.
   - UI updates to ToolWindows and editor popups MUST be dispatched via `Dispatchers.EDT` or `ApplicationManager.getApplication().invokeLater()`.

2. **Read/Write Lock Synchronization**:
   - All PSI tree reads must occur inside a read action (`runReadAction`).
   - All modifications to documents or workspace files must execute inside a write action (`runWriteAction`) within a Command (`CommandProcessor.getInstance().executeCommand()`).
   - If the IDE is in "Dumb Mode" (indexing), PSI resolution features must either defer execution via `DumbService.getInstance(project).runWhenSmart()` or display informative placeholder badges.

3. **JCEF Webview Security Constraints**:
   - Java Chromium Embedded Framework (JCEF) browser instances hosting the Percipience Dashboard must enforce strict Content-Security-Policy (CSP) with `script-src 'self'`.
   - Communication between JCEF JavaScript and the Kotlin plugin layer must use asynchronous query handlers (`CefMessageRouterHandlerAdapter`) with verified request nonce validation.
```

---

## 3. Specialized Domain Subagents & Workflows (`.nb/agentic/custom/`)

### 3.1. `.nb/agentic/custom/agents/agent_jetbrains_plugin_architect.yaml`
- **Role**: JetBrains Platform SDK, Gradle IntelliJ Plugin, PSI Navigation & ToolWindow Architecture Auditor
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_jetbrains_arch_01`
- **Module Scope**: `workplace/modules/mod_intellij_plugin/`

### 3.2. `.nb/agentic/custom/agents/agent_psi_ast_bridge_specialist.yaml`
- **Role**: PSI Visitor, AST Token Compression & Wire Contract Inspection Annotator
- **Model Tier**: `Tier_B` (`claude-3-5-haiku / flash`, `gemini-2.0-flash`, `gpt-4o-mini`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_psi_bridge_01`
- **Module Scope**: `workplace/modules/mod_intellij_plugin/src/main/kotlin/com/neutronbinary/percipience/psi/`

### 3.3. `.nb/agentic/custom/agents/agent_intellij_ui_ux_engineer.yaml`
- **Role**: Swing/JCEF ToolWindow, Gutter LineMarkers, Context Actions & Quick-Fixes
- **Model Tier**: `Tier_A` (`claude-3-7-sonnet / pro`, `gemini-2.0-pro`, `gpt-4o`)
- **Sandboxed Worktree**: `.nb/workspaces/wt_intellij_ui_01`
- **Module Scope**: `workplace/modules/mod_intellij_plugin/src/main/kotlin/com/neutronbinary/percipience/toolwindow/`

---

## 4. Virtual End-to-End Emulation Bridge & UI Action Architecture

```mermaid
sequenceDiagram
  autonumber
  participant Dev as Developer in PyCharm
  participant Editor as IntelliJ Editor (PSI Engine)
  participant Bridge as PSI AST Bridge (com.neutronbinary.percipience.psi)
  participant Daemon as Percipience Daemon (bin/percipience)
  participant ToolWin as Percipience ToolWindow (JCEF / Swing)
  participant Ledger as Merkle Chain (.nb/context/ledger)

  Note over Dev,Editor: 1. Code Edit & Real-Time PSI Contract Inspection
  Dev->>Editor: Open and edit workplace/modules/mod_service/src/service.py
  Editor->>Bridge: Trigger LocalInspectionTool on PSI Tree (PyFunction)
  Bridge->>Bridge: Verify against .nb/context/contracts/service_contract.yaml
  Bridge-->>Editor: Display Gutter Marker & Inline Diagnostic: [✔ CONTRACT VALID]

  Note over Dev,Daemon: 2. AST Token Compression Preview & Pre-Prompt Pruning
  Dev->>Editor: Click Context Action: "Inspect Percipience AST Token Pruning"
  Editor->>Bridge: Extract PSI Class & Function Signatures (Strip bodies)
  Bridge->>Bridge: Compute Token Metrics (Raw: 1,840 tokens -> Pruned: 412 tokens, 77.6% savings)
  Bridge-->>ToolWin: Update Token FinOps Widget & AST Difference Viewer

  Note over Dev,ToolWin: 3. Autonomous Workflow Execution & ToolWindow Feedback
  Dev->>ToolWin: Trigger Action: "Run Layered Verification Workflow"
  ToolWin->>Daemon: Dispatch JSON-RPC: execute_workflow("wf_intellij_pycharm_plugin_delivery")
  Daemon->>Daemon: Execute DAG steps via background Kotlin Coroutine
  Daemon->>Ledger: Append Merkle Block RP_INTELLIJ_PLUGIN_001
  Daemon-->>ToolWin: Stream execution events (100% Complete, [✔ HEALTHY])
  ToolWin-->>Dev: Refresh live Mermaid DAG and display green status notification
```

### 4.7. Tier-Permission-Aware Control Plane & Dynamic Action Matrix

The Percipience IntelliJ / PyCharm plugin dynamically resolves the user's active billing tier and selectively displays, enables, and manages Control Plane buttons:

```mermaid
graph TD
  Resolver["WorkspaceLedgerReader.resolveTier()"]
  
  subgraph Tier_Entitlements["Dynamic Tier Permissions"]
    FreeTier["plan_free (Community)"]
    TeamTier["plan_team"]
    BizTier["plan_business"]
    EntTier["plan_enterprise"]
  end

  Resolver --> FreeTier
  Resolver --> TeamTier
  Resolver --> BizTier
  Resolver --> EntTier

  subgraph Free_Buttons["Core Gatekeeper Actions (All Tiers)"]
    BtnBoot["🚀 Bootstrap / Verify Workspace"]
    BtnGate["🚦 Run PR Gatekeeper"]
    BtnAudit["🛡️ Verify Merkle Chain"]
    BtnCicd["▶ Autonomous CI/CD Pipeline"]
    BtnVal["🔍 Validate Layered Context"]
    BtnTok["⚡ Token Savings Summary"]
  end

  subgraph Team_Buttons["Team Tier Actions [Team+]"]
    BtnWt["🌿 Manage Worktrees"]
    BtnAgent["🤖 Specialist Agents Registry"]
    BtnDriftChk["🔄 Anti-Drift Parity Check"]
  end

  subgraph Biz_Buttons["Business Tier Actions [Business+]"]
    BtnPack["📦 Package Sealed NBPack"]
    BtnProv["🌐 Gateway Provisioner"]
    BtnDriftRep["🧠 Cognitive Parity Report"]
  end

  subgraph Ent_Buttons["Enterprise Dedicated Actions [Enterprise]"]
    BtnSwarm["🐝 Swarm Triad Orchestrator"]
    BtnVpc["🔒 Private VPC Air-Gapped Sync"]
    BtnWorm["📜 Immutable WORM Cloud Egress"]
  end

  FreeTier --> Free_Buttons
  TeamTier --> Free_Buttons & Team_Buttons
  BizTier --> Free_Buttons & Team_Buttons & Biz_Buttons
  EntTier --> Free_Buttons & Team_Buttons & Biz_Buttons & Ent_Buttons
```

#### Detailed Action Matrix:
| Control Plane Button | CLI Subcommand | Free Community | Team Tier | Business Tier | Enterprise Dedicated |
| :--- | :--- | :---: | :---: | :---: | :---: |
| **Bootstrap Workspace** | `bootstrap` | ✅ | ✅ | ✅ | ✅ |
| **Run PR Gatekeeper** | `gate` | ✅ | ✅ | ✅ | ✅ |
| **Verify Merkle Chain** | `audit --enforce-merkle-chain` | ✅ | ✅ | ✅ | ✅ |
| **Autonomous CI/CD** | `cicd run` | ✅ | ✅ | ✅ | ✅ |
| **Validate Layered Context** | `validate --layered` | ✅ | ✅ | ✅ | ✅ |
| **Token Savings Summary** | `tokens summary` | ✅ | ✅ | ✅ | ✅ |
| **Manage Worktrees** | `worktree list` | ❌ | ✅ | ✅ | ✅ |
| **Specialist Agents Registry**| `agent list` | ❌ | ✅ | ✅ | ✅ |
| **Anti-Drift Parity Check** | `drift check` | ❌ | ✅ | ✅ | ✅ |
| **Package Sealed NBPack** | `layer pack` | ❌ | ❌ | ✅ | ✅ |
| **Gateway Provisioner** | `provision --target all` | ❌ | ❌ | ✅ | ✅ |
| **Cognitive Parity Report** | `drift report` | ❌ | ❌ | ✅ | ✅ |
| **Swarm Triad Orchestrator** | `swarm audit` | ❌ | ❌ | ❌ | ✅ |
| **Private VPC Enclave Sync**| `repo status` | ❌ | ❌ | ❌ | ✅ |
| **Immutable WORM Egress** | `egress list` | ❌ | ❌ | ❌ | ✅ |

---

## 5. Domain-Specific Surgical Rollback & Poisoning Defense

```mermaid
sequenceDiagram
  autonumber
  participant Agent as agent_jetbrains_plugin_architect
  participant WT as Ephemeral Worktree (.nb/workspaces/mod_intellij_plugin)
  participant Gate as Percipience Gatekeeper (Stage 3 & 4)
  participant Sentinel as Poisoning & Threading Sentinel
  participant Ledger as Context Ledger (.nb/context/ledger)

  Agent->>WT: Introduce synchronous network call on UI Thread inside ToolWindowFactory
  WT->>Gate: Submit PR increment
  Gate->>Sentinel: Run EDT Threading Linter & Thread Sanity Oracle
  Sentinel-->>Gate: DETECTED - EDTBlockingViolation: Network I/O detected on Event Dispatch Thread!
  Gate->>Sentinel: Trigger Surgical Rollback for mod_intellij_plugin
  Sentinel->>WT: Reset mod_intellij_plugin to RP_INTELLIJ_PREV
  Sentinel->>Ledger: Record quarantine event in user/hitl/poisoning_quarantine.md
  Sentinel->>Ledger: Seal Merkle Block RP_POISON_ROLLBACK_INTELLIJ
  Gate-->>Agent: Reject PR with stack trace and mandate Kotlin Coroutine background dispatch
```

---

## 6. Encrypted Packaging, Layer Consumption & Separate Tier Bundles

### 6.1. Compiling the Sealed Domain Bundle
```bash
./.nb/bin/percipience layer pack \
  --plan .nb/plan/l1/intellij-pycharm-plugin/concise.md \
  --output .nb/bundles/intellij_pycharm_plugin_domain.nbpack \
  --include-spaces .nb/context/contracts,.nb/context/rules,.nb/agentic/custom
```

### 6.2. Consuming the Encrypted Bundle in Target Repository
```bash
./.nb/bin/percipience layer apply \
  --pack .nb/bundles/intellij_pycharm_plugin_domain.nbpack \
  --in-memory-only \
  --mode multi_module
```

### 6.3. Bundled Free Tier Platform Core Assets & Autonomous Bootstrapping
The IntelliJ/PyCharm plugin ZIP distribution (`.nb/bundles/percipience-intellij-plugin-1.0.0.zip`) packages the offline platform engine within the plugin JAR (`percipience/bin/percipience` as a single static Rust binary with embedded schemas via `rust-embed`). When initialized via `BootstrapWorkspaceAction` or the interactive startup prompt (`PercipienceProjectStartupActivity`), `WorkspaceBootstrapper.kt` extracts:
1. `percipience/bin/percipience` with Unix `0755` executable permissions.
2. `percipience/embedded/` containing embedded schemas, contracts, and rules.
3. `percipience/config/` (`billing_plans.yaml`, `token_compression_rules.yaml`).
4. `percipience/workflows/` — the tier-gated autonomous delivery flows entitled to the active license (`basic_autonomous_cicd.yaml` in Free; `+vscode_plugin_delivery_flow.yaml` in Team; `+commercial_packaging_provisioning_flow.yaml`, `saas_portal_delivery_flow.yaml`, `iot_mobile_delivery_flow.yaml` in Business; all flows incl. `enterprise_sdlc.yaml` in Enterprise) into `.nb/agentic/custom/workflows/`.
5. `percipience/hooks/pre-commit.sh` (strict Merkle/parity guardrail) into `.nb/git_hooks/` and `percipience/scripts/install_git_hook.sh` into `.nb/scripts/`, enabling one-command pre-commit gate installation.
6. `percipience/plan/` (`claude-context-engineering-parent-master-free_plan.md`).
7. Genesis Merkle state ledger (`.nb/context/ledger/context_ledger.yaml`).
8. Claude Model Context Protocol (MCP) server descriptor (`.claude/mcp.json` and `mcp.json`).
9. Claude agent configuration, model tiering routing, and context rule bindings (`.claude/settings.json` and `settings.json`).

### 6.4. Separate Multi-Tier Plugin Bundles for Permission Verification
To test and verify dynamic permission enforcement across all tiers in staging and automated test harnesses, the packager (`./percipience package --target intellij`) generates dedicated tier-aware plugin distributions in `.nb/bundles/`:
- `percipience-intellij-plugin-free-1.0.0.zip`: Community edition pre-provisioned with `plan_free` license and gatekeeper-only surface.
- `percipience-intellij-plugin-team-1.0.0.zip`: Team edition with worktree and custom agent provisioning.
- `percipience-intellij-plugin-business-1.0.0.zip`: Business edition with full platform tools, NBPack encrypted packaging, and multi-tenant provisioner.
- `percipience-intellij-plugin-enterprise-1.0.0.zip`: Enterprise edition with private VPC isolation, swarm triad orchestrator, and WORM cloud egress.
- `percipience-intellij-plugin-1.0.0.zip`: Universal distribution defaulting to active workspace license.

Each tier bundle is assembled by `CommercialPackagerProvisioner.package_tier()`, which mirrors the `CORE_TIER_RULES` engine gating with a per-tier `allowed_workflows` entitlement set: Free ships the baseline CI/CD + IntelliJ delivery flows, Team adds the VS Code delivery flow, Business adds the commercial packaging, SaaS portal, and IoT/mobile flows, and Enterprise ships every flow (including `enterprise_sdlc.yaml`). Git guardrail hooks (`percipience/hooks/pre-commit.sh`) and the installer (`percipience/scripts/install_git_hook.sh`) are bundled into every tier and hydrated into `.nb/git_hooks/` and `.nb/scripts/` by `WorkspaceBootstrapper.kt`.

### 6.5. Offline Local-Filesystem Plugin Auto-Upgrade
Every tier bundle embeds a canonical version manifest at `percipience/version.json` (`manifest_schema`, `plugin_version`, `platform_version`, `tier`, `channel`, `released_at`), emitted by `CommercialPackagerProvisioner.package_tier()` / `provision_target()` via the native Rust engine (mirrored by the Kotlin `PluginUpdateChecker`). No network access is ever performed:

1. **Discover** — `PluginUpdateChecker.discoverLocalCandidates()` scans the ordered local locations `PERCIPIENCE_UPDATE_DIR` → `<workspace>/.nb/bundles` → `<workspace>/.nb/updates` → `~/.percipience/updates` for staged update directories (containing `version.json`) and prebuilt `.jar`/`.zip` plugin archives, transparently unwrapping the JetBrains `<plugin>/lib/<plugin>.jar` distribution layout.
2. **Select** — `selectUpgrade()` chooses the highest `plugin_version` that is strictly newer than the installed plugin and whose `manifest_schema` matches; same/older versions and incompatible schemas are rejected.
3. **Apply** — `applyRuntimeUpgrade()` materializes the candidate payload into the workspace `.nb/` tree (`bin`, `config`, `workflows`, `hooks`, `scripts`, `plan`) with executable bits for `bin`/`hooks`/`scripts`, then records the applied version in `.nb/config/runtime_version.json`.

`PercipienceProjectStartupActivity` triggers the check automatically for configured workspaces; the **Check for Percipience Updates** action (`CheckForUpdatesAction`) triggers it on demand. `PluginUpdateService` surfaces an interactive upgrade prompt, or auto-applies when `PERCIPIENCE_AUTO_UPGRADE=1`. End-to-end coverage lives in `test_21_offline_plugin_auto_upgrade`.

---

## 7. Model Context Protocol (MCP) & Agent Interoperability Across All Bundles

Percipience natively bridges with Anthropic Claude (Claude Code, Claude Desktop, Claude CLI), Google Gemini (Gemini CLI), Cursor, Windsurf, and terminal autonomous agents via the **Model Context Protocol (MCP)**. This capability is baked into **all IntelliJ IDEA and PyCharm plugin distributions** (Free Community, Team, Business, Enterprise Dedicated, and Universal).

### 7.1. MCP Server Architecture & Bridge Topology

```mermaid
graph TD
  subgraph External_Agents["Autonomous Agent Layer"]
    ClaudeCode["Claude Code / Desktop"]
    GeminiAgent["Gemini CLI Agent"]
    CursorAgent["Cursor / Windsurf Agent"]
    TerminalAgent["Embedded Terminal Subagent"]
  end

  subgraph MCP_Config[".claude/mcp.json & .claude/settings.json"]
    MCP_Json[".claude/mcp.json"]
    Settings_Json[".claude/settings.json"]
  end

  subgraph Percipience_MCP_Servers["Percipience MCP Tool Suite"]
    McpCli["percipience (Main CLI Engine)"]
    McpAst["ast_optimizer (6D Token Pruner)"]
    McpGate["gatekeeper (7-Stage CI/CD Guard)"]
    McpMerkle["merkle_auditor (DAG Continuity & Ledger)"]
    McpWt["worktree_manager (Isolated Worktrees)"]
    McpDoc["living_doc_engine (Continuous Sync)"]
  end

  subgraph Platform_Core["Platform Runtime (Rust Native Binary & Crates)"]
    BinCli["./percipience"]
    AstCore["crates/percipience-core"]
    CicdCore["crates/percipience-orchestrator"]
    MerkleCore["crates/percipience-security"]
  end

  ClaudeCode & GeminiAgent & CursorAgent & TerminalAgent --> MCP_Json
  ClaudeCode & GeminiAgent & CursorAgent & TerminalAgent --> Settings_Json

  MCP_Json --> McpCli & McpAst & McpGate & McpMerkle & McpWt & McpDoc
  McpCli & McpAst & McpGate & McpMerkle & McpWt & McpDoc --> BinCli
  BinCli --> AstCore & CicdCore & MerkleCore
```

### 7.2. Canonical `.claude/mcp.json` Sample Schema

When `WorkspaceBootstrapper.kt` initializes any workspace (or when `package_plugin.py` builds any plugin bundle), it generates and maintains the following canonical MCP configuration:

```json
{
  "mcpServers": {
    "percipience": {
      "command": ".nb/bin/percipience",
      "args": [],
      "env": {
        "PERCIPIENCE_TERMINAL_MODE": "1",
        "PERCIPIENCE_AST_COMPRESSION": "1"
      },
      "description": "Percipience Context Engineering CLI for running multi-agent workflows, managing worktrees, and auditing Merkle ledger."
    },
    "ast_optimizer": {
      "command": ".nb/bin/percipience",
      "args": [
        "tokens",
        "summary"
      ],
      "env": {},
      "description": "Polyglot Tree-Sitter 6D AST skeletonization and token pruning engine (cuts prompt overhead by 60-85%)."
    },
    "gatekeeper": {
      "command": ".nb/bin/percipience",
      "args": [
        "gate"
      ],
      "env": {},
      "description": "Automated 7-stage CI/CD gatekeeper validating wire contracts, security invariants, and test regressions."
    },
    "merkle_auditor": {
      "command": ".nb/bin/percipience",
      "args": [
        "audit"
      ],
      "env": {},
      "description": "Cryptographic SHA-256 Merkle DAG state auditor, recovery point validator, and maturity scorecard evaluator."
    },
    "plan_orchestrator": {
      "command": ".nb/bin/percipience",
      "args": [
        "plan",
        "orchestrate"
      ],
      "env": {},
      "description": "Sequential plan module orchestrator generating and tracking agent swarm derivation state."
    },
    "bootstrap_runner": {
      "command": ".nb/bin/percipience",
      "args": [
        "bootstrap"
      ],
      "env": {},
      "description": "5-phase deterministic quad-space workspace bootstrap orchestrator."
    }
  }
}
```

### 7.3. Canonical `.claude/settings.json` Sample Schema

```json
{
  "$schema": "https://json.schemastore.org/claude-settings.json",
  "project_name": "nb_fairyfly",
  "canonical_title": "Neutron Binary Percipience - Enterprise Context Engineering OS & Autonomous CI/CD Gatekeeper",
  "version": "7.5.0",
  "architecture": "Quad-Space Context Engineering (.nb / workplace / user / .claude)",
  "settings_file": ".nb/config/claude_agents_settings.yaml",
  "model_tiering_policy": {
    "provider_agnostic": true,
    "default_model": "claude-3-5-sonnet-20241022",
    "tier_a_frontier": "claude-3-7-sonnet",
    "tier_b_production": "claude-3-5-sonnet-20241022",
    "tier_c_high_throughput": "claude-3-5-haiku-20241022",
    "reference_models": {
      "tier_a": [
        "claude-3-7-sonnet",
        "gemini-2.0-pro",
        "gpt-4o",
        "deepseek-r1"
      ],
      "tier_b": [
        "claude-3-5-haiku",
        "gemini-2.0-flash",
        "gpt-4o-mini"
      ]
    }
  },
  "runtime_environment": {
    "PERCIPIENCE_CLI": ".nb/bin/percipience",
    "PERCIPIENCE_TERMINAL_MODE": "1",
    "PERCIPIENCE_AST_COMPRESSION": "1"
  },
  "context_rules": {
    "jetbrains_threading": ".nb/context/rules/jetbrains_platform_threading_rules.md",
    "psi_read_lock": ".nb/context/rules/psi_read_lock_invariants.md",
    "jcef_security": ".nb/context/rules/jcef_security_invariants.md",
    "sandbox_security": ".nb/context/rules/sandbox_security_rules.md",
    "secret_storage": ".nb/context/rules/secret_storage_rules.md",
    "merkle_ledger": ".nb/context/ledger/context_ledger.yaml"
  },
  "context_contracts": {
    "intellij_manifest": ".nb/context/contracts/intellij_plugin_manifest_contract.json",
    "psi_ast_bridge": ".nb/context/contracts/psi_ast_bridge_contract.yaml",
    "terminal_agent_ast": ".nb/context/contracts/terminal_agent_ast_contract.yaml",
    "daemon_rpc": ".nb/context/contracts/daemon_rpc_contract.json",
    "commercial_provisioning": ".nb/context/contracts/commercial_provisioning_contract.yaml"
  },
  "ignore_patterns": [
    ".git/**",
    ".workspaces/**",
    ".nb/workspaces/**",
    "__pycache__/**",
    "**/*.pyc",
    "build/**",
    ".gradle/**",
    "node_modules/**"
  ],
  "agent_registry": [
    "agent_jetbrains_plugin_architect",
    "agent_psi_ast_bridge_specialist",
    "agent_intellij_ui_ux_engineer",
    "agent_terminal_mode_specialist",
    "agent_commercial_packager_provisioner",
    "agent_living_doc_architect",
    "agent_request_formalizer",
    "contract_compatibility_checker",
    "dependency_cve_sentinel",
    "doc_drift_synchronizer",
    "flaky_test_detector",
    "security_auditor",
    "token_finops_auditor",
    "quality_guard"
  ]
}
```

### 7.4. Terminal Agent Interception & Token FinOps Accounting

1. **Automatic Environment Injection**:
   - `PercipienceTerminalCustomizer.kt` hooks into JetBrains `LocalTerminalCustomizer` extension point.
   - When a developer opens a terminal session or launches Claude Code / Gemini CLI inside IntelliJ/PyCharm, the customizer injects:
     - `PERCIPIENCE_TERMINAL_MODE=1`
     - `PERCIPIENCE_AST_COMPRESSION=1`
     - `PERCIPIENCE_CLI=.nb/bin/percipience`
2. **Transparent Prompt Squeezing (60-85% Token Reduction)**:
   - When external agents query files via MCP or CLI, the AST Pruner strips function/method bodies, AST comments, and unreferenced docstrings according to `.nb/config/token_compression_rules.yaml`.
   - The token savings are logged to `.nb/context/ledger/token_savings_ledger.yaml` with gross USD cost avoidance metrics.
3. **Multi-Bundle Uniformity**:
   - Regardless of whether the user installs the **Free Community Edition** or the **Enterprise Dedicated Edition**, `.claude/mcp.json` and `.claude/settings.json` are automatically provisioned and kept in sync.

### 7.5. Visual Delivery Pipelines & Stage Handled Contracts Governance

1. **ToolWindow Visual Inspector (`createAgentsAndFlowsPanel`)**:
   - The IntelliJ ToolWindow provides an interactive multi-stage visual DAG inspector presenting each stage's execution order, assigned agent/executor, dependencies, and specific wire contracts handled.
2. **Comprehensive 7-Flow Coverage**:
   - `basic_autonomous_cicd.yaml`: Free Community Autonomous CI/CD Pipeline (5 stages, 7 handled contracts).
   - `commercial_packaging_provisioning_flow.yaml`: Commercial Packaging, Multi-IDE Provisioning & Tier Permissions Flow (5 stages, 7 handled contracts).
   - `enterprise_sdlc.yaml`: Enterprise PR Gate with Infosec & FinOps Audit (5 stages, 7 handled contracts).
   - `intellij_pycharm_plugin_delivery_flow.yaml`: IntelliJ IDEA & PyCharm Plugin Delivery Flow (5 stages, 8 handled contracts).
   - `iot_mobile_delivery_flow.yaml`: Connected IoT & Mobile Delivery Flow (3 stages, 5 handled contracts).
   - `saas_portal_delivery_flow.yaml`: Enterprise SaaS Portal Multi-Module Delivery Flow (4 stages, 7 handled contracts).
   - `vscode_plugin_delivery_flow.yaml`: Visual Studio Code Extension Delivery Flow (4 stages, 7 handled contracts).
3. **Stage-to-Contract Traceability**:
   - Every stage explicitly binds handled contracts with relative repository paths (`.nb/context/contracts/*`), schema formats (`yaml_schema`, `json_schema`, `openapi_spec`), verification actions, and invariant descriptions.
