---
sessionId: session-260913-master-parent-plan
tier: plan_free
plan_id: master_parent_free_community
maturity:
  stage: COMPLETED
  implementation_status: production_runtime_with_phase1_bootstrap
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
      capabilities: [CAP-03, CAP-08, CAP-16, CAP-36, IMPL-1.1, IMPL-1.2, IMPL-2.1, IMPL-3.1, IMPL-5.1]
      specs: [.nb/context/contracts/master_parent_framework_contract.yaml]
  successors: []
  emits:
    capabilities: [CAP-03, CAP-08, CAP-16, CAP-36, CAP-37, IMPL-1.1, IMPL-1.2, IMPL-2.1, IMPL-2.2, IMPL-3.1, IMPL-5.1, autonomous_agent_swarm_spawning_basic_tier_phase_1, basic_autonomous_ci_cd_self_repair_loop, embedded_free_tier_plugin_asset_integration_workflow_handoff_hooks_phase_2, embedded_free_tier_plugin_assets_startup_notification, git_hook_auto_installation_pre_commit_validation_phase_1, mandatory_rulesync_agent_rule_projection_local_zero_cost_free_tier, merkle_chain_blocking_validation_phase_1, registry_hook_multi_llm_settings_synchronizer_team_business_enterprise_only, sha_256_merkle_ledger_state_chaining, single_canonical_gatekeeper_binary, tree_sitter_ast_token_reduction]
    specs: [.nb/context/contracts/community_telemetry_schema.json, .nb/context/contracts/free_tier_capability_contract.yaml, .nb/context/rules/community_tier_isolation_invariants.md, .nb/context/rules/open_source_governance_rules.md]
---

# Parent Master Context Engineering Plan (Free Community Edition) — Concise Specification

**Plan ID**: `master_parent_free_community`  
**Capability Rating**: `Free Community Tier (CAP-01 to CAP-21 + CAP-37 + Phase 1 Bootstrap)`  
**Version**: `7.7.0`  
**Operating Modes**: `single_module` (optimized for local development)  
**Phase 1 Bootstrap Status**: ✅ COMPLETE (2026-10-13)  
**Phase 2 Embedded Plugin & Hook Status**: ✅ COMPLETE (2026-10-13)  
**Phase 3 Rulesync Projection Status**: ✅ MANDATORY (post-task + post-compression)

---

## CRITICAL: Phase 1 Essential Capabilities (INCLUDED IN FREE TIER)

**Status**: ✅ ALL IMPLEMENTED & PRODUCTION READY FOR FREE TIER

The following capabilities are now **MANDATORY** for Free Community Edition:

1. **IMPL-1.1: Git Hook Auto-Installation** ✅ COMPLETE
   - Pre-commit hooks auto-installed (local & CI/CD)
   - Validates context ledger consistency on every commit
   - File: `.github/workflows/percipience.yml` (+6 lines)
   - Free Tier: ✅ INCLUDED

2. **IMPL-1.2: Pre-Commit Hook Validator** ✅ COMPLETE
   - Local validation: Merkle chain, semantic parity ($S_{SP} \geq 0.95$), ledger consistency
   - No token cost (runs locally before CI/CD)
   - File: `.nb/git_hooks/pre-commit.sh` (NEW, 88 lines)
   - Free Tier: ✅ INCLUDED

3. **IMPL-2.1: Autonomous Agent Swarm Spawning** ✅ COMPLETE
   - Basic agents spawn per PR (quality guard, AST pruner)
   - Enterprise agents (CVE sentinel, contract checker) in paid tiers
   - File: `.github/workflows/percipience.yml` (+11 lines)
   - Free Tier: ✅ INCLUDED (basic agents)

4. **IMPL-5.1: Merkle Chain Blocking Validation** ✅ COMPLETE
   - Broken Merkle chains now BLOCK CI/CD
   - Cryptographic ledger integrity enforced
   - File: `.github/workflows/percipience.yml` (+8 lines enhanced)
   - Free Tier: ✅ INCLUDED

**Bootstrap Health Improvement**: 0.62 → **0.78 / 1.0** (+26%)

**Implementation Tracking**: See `.nb/plan/master/PHASE_1_CAPABILITY_CHECKLIST.md` for complete checklist and Phase 2-4 roadmap.

---

## CRITICAL: Phase 2 Embedded IDE Plugin Assets & Workflow Hooks (IMPLEMENTED)

**Status**: ✅ IMPLEMENTED (2026-10-13)

1. **Embedded Free Tier Platform Assets** ✅ COMPLETE
   - The IntelliJ / PyCharm plugin distribution (`.nb/bundles/percipience-intellij-plugin-1.0.0.zip`) packages the canonical free-tier runtime under its internal JAR resources (`percipience/`):
     - `percipience/bin/percipience` — single static Rust CLI binary (Unix `0755` applied on extraction).
     - `percipience/config/` — `billing_plans.yaml`, `token_compression_rules.yaml`.
     - `percipience/embedded/` — embedded Rust engine assets and schemas via `rust-embed` for offline, zero-dependency execution.
     - `percipience/agentic/custom/workflows/` — ready-to-run free-tier workflows (`basic_autonomous_cicd.yaml`).
     - `percipience/plan/` — the free community and parent master plan templates.
   - Free Tier: ✅ INCLUDED

2. **Workflow Hook Binding Validation in Free Workflows** ✅ COMPLETE
   - The free-tier `basic_autonomous_cicd.yaml` pipeline links its steps through deterministic handoff hooks (`hook_hygiene_to_pruner`, `hook_pruner_to_verifier`, `hook_verifier_to_docs`, `hook_docs_to_merkle`).
   - Free Tier: ✅ INCLUDED

3. **Registry / Hook / Multi-LLM Settings Synchronizer** — Team / Business / Enterprise only
   - `IMPL-2.2` (`agent_registry_synchronizer`) reconciles the `agent_registry`, `context_rules`, `context_contracts`, `workflow_registry`, and `workflow_hooks` sections of every LLM settings file (Claude Code, Gemini CLI, Aider, Cursor CLI) against canonical filesystem sources.
   - Free Tier: ❌ NOT INCLUDED (Free tier operates strictly through the embedded gatekeeper CLI and plugin UI).

**Phase 2 Health Target**: 0.78 → **0.86 / 1.0** (+11%)

---

## MANDATORY: Phase 3 Rulesync Unified Agent Rule Projection (CAP-37 / IMPL-3.1, Free Tier Included)

**Status**: ✅ MANDATORY for the Free Community tier — local, zero-cost, no account required.

1. **Single source of truth** — `.rulesync/` only (`rules/`, `mcp.json`, `models.json`, `commands/`, `subagents/`, `skills/`, `hooks/`, `permissions/`, `checks/`, `workflows/`, selected in `rulesync.jsonc`). Generated tool files are build artifacts and **never hand-edited**.
2. **Full-matrix projection** — `rulesync generate --targets "*" --features "*"` renders all eleven features for every supported target: Claude Code, Codex CLI (`AGENTS.md`), GitHub Copilot, Cursor, Gemini CLI, OpenCode, Cline, Zed, JetBrains AI Assistant / Junie, Amp, Warp, Qwen Code, Kiro.
3. **MANDATORY execution points** (both, in this order):
   - **After every heavy task** — republish rules, commands, subagents, skills, model pins and permissions before handoff.
   - **After context compression** (`CAP-03` / `CAP-25`) — compression rewrites the canonical rule and plan projections; regenerating afterwards is what keeps every tool consistent with the compressed truth.
   - Compression **before** rulesync, rulesync **before** the Merkle seal. Running rulesync before compression is a contract violation.
4. **Drift gate** — `rulesync generate --check --targets "*" --features "*"` must exit `0`; staleness halts sealing with `RULESYNC_PROJECTION_DRIFT` and enters the bounded self-healing loop ($N \le 3$).
5. **Deterministic and idempotent** — unchanged inputs never rewrite outputs. `--dry-run` previews the plan; `rulesync doctor --strict` diagnoses configuration read-only.
6. **Local toolchain** — `npx --yes rulesync@<pinned-version>`, checksum-verified single binary, or Homebrew tap. Missing runner = `RULESYNC_UNAVAILABLE` (gate failure, never a silent skip).

```bash
# Post-task and post-compression projection (MANDATORY)
rulesync generate --targets "*" --features "*"

# Drift gate before the Merkle seal (exit 1 when stale)
rulesync generate --check --targets "*" --features "*"
```

**Lifecycle order**: `heavy task` → `context compression` → `rulesync generate` → `rulesync generate --check` → `merkle seal`.

---

## 1. Executive Summary & Free Plan Scope

The **Percipience Parent Master Context Engineering Plan (Free Community Edition)** delivers a deterministic, tamper-evident, and token-efficient AI-driven software engineering framework for individual developers, open-source maintainers, and community teams:
- **Rust Native Single Binary Platform**: Sole static binary executable `./percipience` (< 15MB) with zero Python or virtualenv dependencies.
- **Single Canonical Binary (`./percipience`)**: Sole, cross-platform executable platform entry point across macOS, Linux, and Windows.
- **Embedded Free Tier Assets in IDE Plugins**: Bundled native binary and runtime assets directly in IntelliJ / VSCode plugin distributions for zero-dependency operation.
- **Interactive Workspace Startup Activity**: Automated detection and prompt on project open for uninitialized workspaces.
- **High-Efficiency Token Reduction**: 60%–80% context compression via AST skeletonization and attention budgeting.
- **Cryptographic Merkle State Chain**: Continuous SHA-256 tamper-evident ledger tracking all artifact modifications.
- **Basic Autonomous CI/CD Setup**: Lightweight workspace hygiene, single-attempt bounded self-repair, and contract verification.
- **Granular Sandbox Permissions**: Security broker for local and embedded LLMs.
- **Attested Handover & Guaranteed Delivery**: Zero-drift attested tokens ($S_{SP} \ge 0.95$), persistent outbox/inbox queues, single-use nonce replay defense, and topological cycle sentinel (`GAP-AGT-19`).

```mermaid
graph TD
  subgraph Free_Plan_Workspace["Free Plan Quad-Space Architecture"]
    UserSpace["user/<br/>• inputs/ (MVS Inputs)<br/>• hitl/ (Quarantine)<br/>• outputs/ (Observability)"]
    WorkplaceSpace["workplace/<br/>• src/ & modules/ (Project Code)<br/>• config/ (Project Policy)<br/>• docs/ (Living Specs)"]
    
    subgraph Agentic_CICD_Platform["Rust Native Percipience Platform"]
      NBCli["./percipience<br/>(Sole Canonical Gatekeeper Static Binary)"]
      NBCrateCore["crates/percipience-core<br/>(Merkle Engine, AST Pruner, DAG Engine)"]
      NBCrateOrch["crates/percipience-orchestrator<br/>(Autonomous CI/CD & Hook Runner)"]
      NBContext[".nb/context/<br/>(Contracts, Invariants, Merkle Ledger)"]
      NBAgentic[".nb/agentic/<br/>(Prompts, Workflows, Local Agents)"]
    end
  end

  NBCli --> NBCrateCore
  NBCli --> NBCrateOrch
  NBCrateCore --> NBContext
  NBCrateOrch --> NBAgentic
```

---

## 2. Core Gatekeeper CLI & Workflows

```bash
# Gatekeeper verification
./.nb/bin/percipience gate

# Merkle ledger audit
./.nb/bin/percipience audit

# Autonomous CI/CD pipeline
./.nb/bin/percipience cicd run

# Layered context validation
./.nb/bin/percipience validate --layered

# Token FinOps metrics summary
./.nb/bin/percipience tokens summary

# Semantic parity & anti-drift check
./.nb/bin/percipience drift check

# Commercial packaging & provisioning
./.nb/bin/percipience package --tier free
./.nb/bin/percipience provision --tenant tenant_community_default --tier free --target all
./.nb/bin/percipience permission check --tier free --feature basic_platform_tools_exposure

# MANDATORY: project .rulesync/ to every agent surface (after task and after compression)
rulesync generate --targets "*" --features "*"

# Drift gate: fails when any generated tool config is stale
rulesync generate --check --targets "*" --features "*"
```
