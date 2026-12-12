<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Reports</span>
</div>

# Python Replacement Assessment: `workplace/modules`, `workplace/portal`, `workplace/core`

> **Date:** 2026-12-12  
> **Status:** Assessment (no migration executed)  
> **Scope:** Python source under `workplace/modules`, `workplace/portal`, `workplace/core`  
> **Intent:** Move toward **Rust, Kotlin, Swift** wherever possible, while preserving platform invariants (Quad-Space boundaries, Merkle/audit contracts, gatekeeper behavior, and wire contracts).

---

## 1. Executive Summary

Python in the assessed scope is **not one problem**—it falls into three different categories with different replacement paths:

| Scope | Python footprint (current) | Role | Replacement posture |
|---|---:|---|---|
| `workplace/core` | 51 files, ~17,680 LOC | Platform engine logic (security, fleet, worktrees, policy, packaging, orchestration helpers) | **Primary Rust migration target.** Highest value and highest leverage; several Rust crates already exist. |
| `workplace/portal` | 12 files, ~3,091 LOC (`request_handler.py` alone 2,549 LOC, ~126 `/api/` routes) | SaaS/control-plane HTTP portal + template rendering + state | **Migrate backend to Rust (Axum/Tokio).** `percipience-server` exists but is a 3-endpoint stub; portal is the real surface. |
| `workplace/modules` | 6 files, ~570 LOC | Build/packaging scripts + mock/fixture bridges for IDE plugins | **Small, low-risk.** Move to Kotlin/Gradle (IntelliJ side), Node/TS build tooling or Rust packager (VS Code side), and Kotlin/Swift only where a native module exists. |

**Bottom line:** Python can be eliminated from `workplace/portal` and substantially reduced in `workplace/core` by consolidating on the existing Rust workspace. `workplace/modules` is already mostly non-Python (Kotlin/TS) and needs only small script replacements.

---

## 2. Inventory (evidence-based)

### 2.1 `workplace/core` (51 Python files, ~17,680 LOC)

Largest modules (by LOC):

| File | LOC | Notes / target |
|---|---:|---|
| `commercial_packager_provisioner.py` | 978 | Overlaps `percipience-packager` crate; Rust. |
| `fleet_manager.py` | 897 | Fleet/control plane; Rust service/lib. |
| `plan_module_orchestrator.py` | 724 | Overlaps `percipience-orchestrator`; Rust. |
| `handoff_validator.py` | 669 | Security/contract boundary; Rust (`percipience-security`/core). |
| `tenant_manager.py` | 656 | Control-plane state/tenancy; Rust. |
| `terminal_agent_ast_proxy.py` | 615 | AST proxy; Rust (shares AST/parity core). |
| `agent_registry_synchronizer.py` | 610 | Registry/sync; Rust. |
| `security_mesh_engine.py` | 551 | Security; Rust (`percipience-security`). |
| `project_policy_engine.py` | 540 | Policy evaluation; Rust. |
| `agent_plugin_engine.py` | 529 | Plugin dispatch; Rust (trait-based). |
| `vector_retrieval_engine.py` | 485 | Retrieval; Rust (or keep isolated behind trait). |
| `plugin_update_resolver.py` | 477 | Update resolution; Rust. |
| `git_bundle_transport.py` | 464 | Git/transport; Rust. |
| `dynamic_dag_orchestrator.py` | 455 | Orchestration; Rust. |
| `fleet_agent.py` | 445 | Agent runtime; Rust (or Swift for macOS-native agent, see §4.3). |

Representative capability areas present: adversarial fuzzing, AST/cognitive routing, Merkle/token/finops helpers, worktree lease/GC, git bundle transport, KMS/OIDC/security mesh, tenant/project scaffolding, fleet manager/agent, swarm dispatch, guardrails/sanitizers, packaging/provisioning.

### 2.2 `workplace/portal` (12 Python files, ~3,091 LOC)

| File | LOC | Role |
|---|---:|---|
| `core/request_handler.py` | 2,549 | Monolithic HTTP handler; dispatches ~126 `/api/*` routes; imports 43 `core.*` modules. |
| `core/state.py` | 148 | In-memory session/demo state. |
| `templates/renderer.py` | 80 | HTML template rendering. |
| `content/manager.py` | 72 | JSON content loading. |
| `server.py` | 75 | Entry point (HTTPServer/uvicorn wiring). |
| `core/asgi_adapter.py` | 84 | ASGI adapter. |
| `routes/router.py` | 58 | Route registry (lightweight). |
| other `__init__.py` files | 0 | package markers. |

The portal backend is a Python monolith that directly couples to 43 core engines. A Rust Axum server already exists (`workplace/crates/percipience-server`, 77 LOC) but only exposes `/health`, `/api/commercial/tiers`, `/api/observability/workflows`.

### 2.3 `workplace/modules` (6 Python files, ~570 LOC)

| File | LOC | Role | Target |
|---|---:|---|---|
| `mod_intellij_plugin/package_plugin.py` | 216 | Gradle/plugin packaging helper | Kotlin/Gradle task (or Rust packager CLI). |
| `mod_vscode_extension/package_extension.py` | 157 | VSIX packaging helper | Node/TS script or Rust packager CLI. |
| `mod_vscode_extension/templates/bridge/mock_vscode_ipc_host.py` | 54 | test/fixture bridge | Keep as dev fixture or port to TS (Node). |
| `mod_vscode_extension/templates/bridge/virtual_lsp_fixture.py` | 50 | test/fixture bridge | Keep as dev fixture or port to TS/Rust. |
| `mod_intellij_plugin/templates/bridge/mock_jetbrains_daemon.py` | 56 | test/fixture bridge | Kotlin/JVM test fixture. |
| `mod_intellij_plugin/templates/bridge/virtual_psi_fixture.py` | 37 | test/fixture bridge | Kotlin/JVM test fixture. |

Non-Python module surface (already aligned): IntelliJ plugin is Kotlin (30 `.kt` sources) + Gradle; `mod_billing_metering` is TypeScript; other web modules (`mod_portal_marketing`, `mod_tenant_onboarding`, `mod_observability_usage`, `mod_shared_infra_bridge`) are TS/JS-facing. **No Swift sources currently exist under `workplace/modules`.**

---

## 3. Existing Rust/Kotlin/Swift baseline (reuse, do not duplicate)

- **Rust (already present):** `workplace/crates/` contains `percipience-core`, `percipience-orchestrator`, `percipience-security`, `percipience-server` (Axum), `percipience-packager`, `percipience-lsp`, `percipience-cli` (canonical `percipience` binary). This is the natural landing zone for core/portal-backend logic.
- **Kotlin (already present):** `workplace/modules/mod_intellij_plugin` (30 Kotlin sources, Gradle/KTS build). Kotlin is the correct native language for JetBrains plugin/module code.
- **Swift (presently absent):** no Swift module in scope today. Swift is applicable only for macOS-native deliverables (see §4.3).
- **Legacy overlap:** `.nb/core_legacy` holds Python implementations for many engines that also exist in `workplace/core` and/or Rust crates; portal currently imports 43 `core.*` modules across these locations. Migration must collapse this duplication, not add a third copy.

---

## 4. Target language mapping

### 4.1 Rust — primary target (core + portal backend)

Use Rust where code is **deterministic, security-sensitive, performance-sensitive, long-running, or contract-bearing**:
- `workplace/core` engine logic (Merkle/ledger helpers, parity, policy, security mesh/KMS/OIDC guards, worktree/lease GC, git bundle transport, fleet/orchestration state, packaging/provisioning).
- Portal backend/API surface (rebuild on Axum in `percipience-server`; reuse `percipience-core/security/orchestrator/packager`).
- CLI-facing and CI-facing automation (extend `percipience-cli`; remove Python script entry points where a CLI subcommand exists).

**Why:** memory safety, single static binary, aligns with existing crates/CLI, fits Axum/Tokio server already started, strong typing for wire contracts.

### 4.2 Kotlin — native JVM/IDE module target

Use Kotlin where code is **JetBrains-platform or JVM/Gradle-native**:
- IntelliJ plugin code (already Kotlin) — keep Kotlin.
- `mod_intellij_plugin/package_plugin.py` and JVM-side bridge fixtures (`mock_jetbrains_daemon.py`, `virtual_psi_fixture.py`) -> Kotlin (Gradle tasks / test fixtures / small JVM utilities).
- Build/verification glue that runs inside Gradle: Kotlin DSL / Kotlin tasks, not Python.

**Why:** native to the plugin toolchain, type-safe, no extra Python runtime in the plugin build path.

### 4.3 Swift — macOS-native target (limited, but use where possible)

Use Swift where code is **macOS/Apple-native user-facing or system-integrated**:
- A future `mod_fleet_menubar` / fleet status menu-bar agent (referenced historically; directory not present today) should be **Swift** (SwiftUI/AppKit), not Python.
- macOS-local notification/launch-agent helpers for fleet/portal health (if introduced) — Swift.
- Any iOS/iPadOS companion surface (out of current scope) — Swift.

**Why:** native macOS integration, distribution/signing, low runtime overhead.

**Constraint (be explicit):** Swift is **not** a fit for Linux-hosted portal/core engines, the Rust CLI/server, or JVM/Gradle plugin internals. "Where ever possible" therefore means: all macOS-native agent/UI surfaces in scope become Swift; everything else falls to Rust or Kotlin.

### 4.4 Where NOT to force Rust/Kotlin/Swift

| Area | Keep / use instead | Reason |
|---|---|---|
| Web front-end modules (`mod_portal_marketing`, `mod_tenant_onboarding`, `mod_observability_usage`, `mod_billing_metering` TS) | TypeScript/JS (existing) | Browser/Node ecosystem; Rust only via WASM when a measured hotspot justifies it. |
| VS Code extension (`mod_vscode_extension` TS) | TypeScript | VS Code extension host API is JS/TS-native. |
| One-off dev fixtures/mocks | Simplest native option (TS for VS Code, Kotlin for IntelliJ, Rust for core) | Avoid Python, but don't over-engineer throwaway fixtures. |
| Data/schema docs, YAML/JSON content | Data (no runtime) | N/A. |

---

## 5. Module-by-module assessment

### 5.1 `workplace/core` (migrate to Rust)

> **Status as of 2026-12-12**: Phase P0 complete (inventory + baseline). Five groups implemented. Remaining groups tracked for P3/P4.

| Group | Representative files | Target crate | Status | Tests |
|---|---|---|---|---|
| **Policy engine** | `project_policy_engine.py` | `percipience-core::policy` | ✅ **Implemented** | 6 passing |
| **PII / secrets vault** | `pii_sanitizer.py` | `percipience-security::pii` | ✅ **Implemented** | 7 passing |
| **Multi-tenant RBAC / ReBAC** | `security_mesh_engine.py` (RBAC layer) | `percipience-security::rbac` | ✅ **Implemented** | 8 passing |
| **Worktree lease manager** | `worktree_engine.py` | `percipience-fleet::worktree` | ✅ **Implemented** | 5 passing |
| **Fleet coordinator / FinOps** | `fleet_manager.py`, `fleet_agent.py` | `percipience-fleet::fleet` | ✅ **Implemented** | 6 passing |
| Merkle / ledger / parity / AST / token | (overlaps `.nb/core_legacy`) | `percipience-core` | ✅ Pre-existing | 10 passing |
| Security (guardrails / handoff) | `kms_broker.py`, `prompt_injection_guard.py`, `output_guardrail_validator.py` | `percipience-security` | ✅ Pre-existing | 4 passing |
| Orchestration / DAG / plan / swarm | `plan_module_orchestrator.py`, `dynamic_dag_orchestrator.py`, `handoff_validator.py` | `percipience-orchestrator` | ✅ Pre-existing | 55 passing |
| Packaging / provisioning / tenant | `commercial_packager_provisioner.py`, `tenant_manager.py` | `percipience-packager` | ✅ Pre-existing | 3 passing |
| OIDC / mTLS / adaptive auth / WebAuthn | `oidc_authenticator.py`, `security_mesh_engine.py` (WebAuthn/TOTP layers) | `percipience-security` (extend) | 🔵 Planned P3 | — |
| Cognitive router / attention budgeter | `cognitive_router.py`, `attention_budgeter.py` | `percipience-core` (extend) | 🔵 Planned P3 | — |
| Test / benchmark helpers | `adversarial_fuzzer.py`, `agent_benchmark_harness.py` | Rust (proptest/criterion) or CLI | 🔵 Planned P4 | — |

**Rust workspace after §5.1 implementation — 108 tests, 0 failures:**

| Crate | New modules | New tests |
|---|---|---|
| `percipience-core` | `policy` | 6 |
| `percipience-security` | `pii`, `rbac` | 15 |
| `percipience-fleet` *(new crate)* | `worktree`, `fleet` | 11 |

**Deduplication note**: the Python equivalents remain in `workplace/core` as the Python test suite (355 tests) still imports them. Replace each with a thin shim once the Python tests are updated for each domain in P3.

### 5.2 `workplace/portal` (migrate to Rust / Axum)

| Component | Target | Effort | Risk | Notes |
|---|---|---:|---:|---|
| `server.py` + `asgi_adapter.py` | `percipience-server` (Axum/Tokio) binary | S/M | Med | Replace dual HTTPServer/ASGI Python path with one Axum service. |
| `core/request_handler.py` (2,549 LOC, 126 routes) | Axum routers/handlers in `percipience-server` (modularized) | **L** | High | Biggest single item; split by route domain (auth, observability, security, swarm, tenant, finops). |
| `core/state.py` | Rust state (typed, `Arc`/`RwLock` or persisted store) | M | Med | Define explicit state model; remove ad-hoc dict sessions. |
| `content/manager.py` + JSON content | Rust loader or static embed (`include_str!`/asset dir) | S | Low | Content is data-driven already. |
| `templates/renderer.py` + HTML templates | Askama/minijinja server-side templates, or keep static HTML + JSON API | M | Med | Prefer API + static frontend to shrink server surface. |
| Static assets (`static/`, templates) | Keep as assets served by Axum | S | Low | No Python dependency. |

### 5.3 `workplace/modules` (remove remaining Python)

| Component | Target | Effort | Risk | Notes |
|---|---|---:|---:|---|
| `mod_intellij_plugin/package_plugin.py` | Gradle/Kotlin task (or `percipience packager` subcommand) | S | Low | Plugin is already Kotlin/Gradle; make packaging native. |
| `mod_vscode_extension/package_extension.py` | npm/TS script (`vsce`/node) or `percipience packager` | S | Low | Extension is TS; keep toolchain native. |
| `mod_intellij_plugin/templates/bridge/*.py` | Kotlin/JVM fixtures | S | Low | Align with plugin language. |
| `mod_vscode_extension/templates/bridge/*.py` | TS/Node fixtures (or small Rust helper) | S | Low | Align with extension language. |
| (future) `mod_fleet_menubar` macOS agent | **Swift** (SwiftUI/AppKit) + Rust core via FFI/CLI | M | Med | The clearest Swift opportunity in the modules area. |

---

## 6. Migration strategy (contract-first, strangler)

1. **Do not big-bang rewrite.** Port by contract/route/engine boundary behind stable interfaces.
2. **Make Rust the source of truth where it already exists.** Extend `percipience-*` crates; delete Python duplicates once parity is proven.
3. **Strangler for the portal:** stand up Axum routes in `percipience-server` that mirror existing `/api/*` responses; front with one router; cut over route-group by route-group; retire `request_handler.py` last.
4. **Contract parity gates:** for each ported engine/route, keep golden fixtures (request/response JSON, ledger/merkle vectors, policy decisions) and require identical outputs.
5. **Collapse duplication:** converge `workplace/core` + `.nb/core_legacy` Python into Rust crates; keep a single import/dispatch path.
6. **FFI/CLI seams for Swift/Kotlin:** prefer calling the Rust `percipience` binary / local service over embedding Python. Swift menubar agent -> invokes Rust CLI or local API; Kotlin plugin -> existing bridge/LSP/CLI.
7. **Delete replaced Python in the same change set** (or immediately after) to prevent drift; gate with `rg '\.py$' workplace/{core,portal,modules}` trending to zero.

### Suggested phase plan

| Phase | Scope | Outcome | Exit criteria |
|---|---|---|---|
| P0 (now) | Inventory + contract freeze | This assessment; route/engine ownership map; golden fixtures captured. | Baseline fixtures for portal routes + core engines. |
| P1 (quick wins) | `workplace/modules` Python scripts/fixtures (6 files) | Zero Python in modules (or only explicitly-justified dev fixtures). | `find workplace/modules -name '*.py'` empty (or allowlisted). |
| P2 | Portal backend skeleton | Axum serves static/content + `/api/health` + auth/session + read-only observability routes; Python portal delegates then removed per route group. | Route parity for migrated groups; p95 latency no worse. |
| P3 | Core engines by domain | Security/policy/merkle/worktree/fleet moved into Rust crates with parity tests. | Python `core.*` imports shrink to zero for migrated domains. |
| P4 | Portal full cutover | `request_handler.py` retired; `percipience-server` owns full API. | Python removed from `workplace/portal`. |
| P5 | Core cleanup + macOS Swift agent | Remaining Python core deleted; Swift menubar agent (if built) talks to Rust. | `find workplace/core -name '*.py'` empty; Swift agent uses Rust core/CLI. |

---

## 7. Risks and constraints

- **Behavioral parity:** `request_handler.py` encodes many implicit behaviors across 126 routes; route-by-route golden tests are mandatory.
- **Security-sensitive code:** KMS/OIDC/mesh/guardrails/sanitizers require threat-model review and negative tests during port.
- **Concurrency/state model:** Python in-memory state (`CLIENT_SESSIONS`, demo/global state) must become explicit, thread-safe Rust state with defined lifecycle.
- **Duplicate implementations:** `workplace/core` vs `.nb/core_legacy` vs Rust crates diverge; porting without consolidation recreates drift.
- **Build/toolchain footprint:** adding Swift requires macOS/Xcode toolchain (fine for macOS agent; keep off Linux CI critical path). Kotlin already fits Gradle.
- **Scope honesty:** web UI remains TypeScript; forcing Rust/Kotlin/Swift there gives no value. Swift is applicable only to macOS-native surfaces.
- **Effort reality:** `workplace/core` (~17.7k LOC) + the 2.5k-LOC portal handler are non-trivial; prioritize by risk/usage, not file count.

---

## 8. Recommended immediate next steps

1. **Approve the target mapping:** Rust = core + portal backend; Kotlin = JVM/Gradle/plugin tooling; Swift = macOS-native agent/UI only; TS stays for web/VS Code.
2. **P1 now (low risk):** replace the 6 Python files in `workplace/modules` with native-toolchain equivalents (Gradle/Kotlin tasks, npm/TS or packager CLI) and delete the `.py` files.
3. **Freeze portal contracts:** export golden request/response fixtures for the 126 `/api/*` routes before porting.
4. **Stand up `percipience-server` route modules** mirroring portal route groups, starting with read-only/health/observability (already partially stubbed).
5. **Pick the first core domain to port** (recommend: worktree/lease GC + packaging/provisioning, since `percipience-packager`/core already exist) and define parity tests.
6. **Track a single metric:** `python file count / LOC` in `workplace/{core,portal,modules}` per release, trending to zero.

---

## 9. Decision summary

| Question | Answer |
|---|---|
| Can Python be removed from `workplace/modules`? | **Yes, near-term.** Only 6 files / 570 LOC; all have native Kotlin/TS/Rust homes. |
| Can Python be removed from `workplace/portal`? | **Yes, medium-term.** Rebuild on Axum (`percipience-server`); main work is the 2,549-LOC / 126-route handler. |
| Can Python be removed from `workplace/core`? | **Yes, phased.** ~17.7k LOC across 51 engines; consolidate into existing Rust crates with contract-parity gates. |
| Where does Swift fit? | **macOS-native agent/UI only** (e.g. fleet menubar). Not a fit for server/core/JVM internals. |
| Where does Kotlin fit? | **IntelliJ/JVM/Gradle-native code** (already the plugin language). |
| Biggest risk? | Portal/core behavior parity and security-engine correctness during port. |
| Biggest enabler? | Existing Rust workspace (`percipience-core/security/orchestrator/server/packager/cli`) — extend, don’t restart. |
