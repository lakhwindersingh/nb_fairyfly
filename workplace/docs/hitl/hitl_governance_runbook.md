<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">HITL Governance Runbook</span>
</div>

# Human-in-the-Loop (HITL) Governance Runbook

> **Workspace**: `nb_fairyfly`  
> **Governing Architecture**: [Parent Master Plan](/.nb/plan/master/parent-master-plan/detailed.md)  
> **Active Sentinel Status**: ✅ No poisoning incidents. No flaky quarantines active.

This runbook consolidates operating procedures for two automated quarantine systems: context poisoning isolation and flaky test detection. Both run non-blocking — they never halt a PR merge for clean sibling modules.

---

## 1. Context Poisoning Quarantine

### What triggers it
The `agent_dependency_cve_sentinel` or any gatekeeper stage that detects hallucinated symbols, mutated wire contracts, or leaked secrets flags the offending agent turn. The engine appends an individual incident file under `docs/hitl/` as `Q_INC_<id>.md` (append-only, one file per incident to prevent concurrent worktree write contention).

### Remediation protocol
1. **Quarantine Isolation** — The offending prompt, AST diff, or hallucinated spec is recorded with:
   - `incident_id` — unique identifier (e.g. `Q_INC_001`)
   - `timestamp` — UTC detection time
   - `culprit_agent` — subagent ID or prompt turn
   - `offending_snippet` — exact text or AST fragment
   - `root_cause` — contract violation, cyclic dependency, or hallucinated symbol
2. **Surgical Rollback** — Only the contaminated module is rewound:
   ```bash
   ./percipience rollback --module <module_id> --target-point <RP_k>
   ```
   Sibling modules are never touched.
3. **Agent State Sanitization** — In-memory context and affected ledger nodes are purged.
4. **Incremental Replay** — Valid downstream increments replay from the verified recovery point.
5. **Resolution & Sign-off** — Human operator updates the incident status to `RESOLVED`.

### Incident storage
- **Active incidents**: individual `Q_INC_<id>.md` files in this directory
- **Rolled-up view**: `user/hitl/poisoning_quarantine.md` (read-only aggregate, machine-generated)

### Current status
*No active poisoning incidents. All modules verified clean against `RP_PLAY3_BOOTSTRAP_001`.*

---

## 2. Flaky Test Quarantine

### What triggers it
The `agent_flaky_test_detector` runs a test 3 times. Any test whose pass/fail outcome varies by ≥ 15% across those runs is classified as flaky per the [Self-Healing Convergence Standard](/workplace/docs/standards/self_healing_convergence_standard.md).

### Remediation protocol
1. **Automatic isolation** — The flaky test is immediately added to `user/hitl/flaky_quarantine.yaml` with its test ID, failure signature, and variance score.
2. **Non-blocking gate** — The PR merge proceeds for all other tests. The flaky test is skipped in future gate runs until stabilized.
3. **Stabilization task** — An automated remediation task is opened (Jira/Linear via MCP) targeting the test.
4. **Mock injection** — If timing or I/O non-determinism is the root cause, a mock is injected and the test is re-admitted.
5. **Sign-off** — Human operator marks the quarantine entry resolved and removes it from `flaky_quarantine.yaml`.

### Incident storage
- **Active quarantine list**: `user/hitl/flaky_quarantine.yaml`
- **Individual incident files**: `F_INC_<test_id>.yaml` in this directory (append-only)

### Current status
*No active flaky quarantines.*

---

## 3. Related Documentation

- [Self-Healing Convergence Standard](/workplace/docs/standards/self_healing_convergence_standard.md) — 3-turn repair theorem and 15% variance threshold
- [CI/CD Gatekeeper Guide](/workplace/docs/guides/ci_gatekeeper.md) — Stage 4 (flaky isolation) and Stage 2 (CVE / poisoning)
- [Surgical Rollback Protocol](/workplace/docs/guides/surgical_rollback.md) — Step-by-step rollback commands
