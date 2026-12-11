# Percipience Platform Policy

This repository is governed by the **Neutron Binary Percipience** context
engineering platform. Every agent, in every tool, follows the policy below.

## Quad-Space architecture and hierarchy

The repository strictly adheres to the **Quad-Space context engineering
architecture**:

- **`.nb/`** — platform core engines (54 engines), wire contracts, Merkle DAG
  ledger, CLI gatekeeper tooling, and centralized configuration at
  [`.nb/config/platform_config.yaml`](.nb/config/platform_config.yaml).
- **`workplace/`** — active modules, application packages, living documentation,
  integration tests, and business logic.
- **`user/`** — formal MVS requests, input parameters, brand tokens, and audit
  artifacts.
- **`.claude/`** — Claude Code configuration, MCP server definitions, and custom
  commands.

Never move files across these spaces without an explicit, recorded decision.

## Runtime and system prerequisites

- **Python**: **3.14+** (3.11+ backward-compatible) with a modern virtual
  environment (`./venv`).
- **Dependencies**: pinned in [`requirements.txt`](requirements.txt) —
  `pytest 9.1.1`, `pydantic 2.14.0`, `cryptography 50.0.1`,
  `fastapi 0.143.0`, `redis 8.1.0`.
- **Rust workspace**: edition **2021 (>= 1.80.0)**. The canonical binary is
  `.nb/bin/percipience`.
- **Test suite**: 320 verified Python tests with a 100% pass rate
  (`pytest workplace/tests/`), plus `cargo test --workspace`. Both must stay
  green.

## Mandatory AST context injection

- **Canonical context location**: the pre-computed, AST-pruned structural
  project context is maintained at
  [`percipience_claude_context.md`](.nb/context/percipience_claude_context.md).
- **Schema and contract adherence**: always respect the wire contracts, public
  API interfaces, and type schemas defined in
  `.nb/context/percipience_claude_context.md`.
- **Implementation inspection**: that file holds AST-pruned skeletons that omit
  function bodies to save 60–85% of tokens. When surgical refactoring or deep
  logic debugging is required, inspect the specific target file directly in
  `workplace/`.

## Platform invariants and tooling

All platform operations are governed by the unified CLI executable
[`.nb/bin/percipience`](.nb/bin/percipience):

- `percipience config show / get` — inspect externalized platform configuration.
- `percipience audit` — cryptographic SHA-256 Merkle DAG audit and context
  maturity scorecard evaluation.
- `percipience gate` — 7-stage CI/CD gatekeeper validating wire contracts,
  security invariants, tests, regressions, and rulesync projection drift.
- `percipience rulesync generate` — project `.rulesync/` to every AI tool.
- `percipience rulesync check` — drift gate; exits non-zero on stale output.
- `percipience test --coverage` — hermetic test pyramid with statement and
  branch coverage reporting.
- `percipience test --total-shards N --shard-index I` — deterministic parallel
  test sharding.
- `percipience sandbox exec` — sub-500ms kernel-isolated MicroVM (Firecracker /
  gVisor) or process-jail execution.
- `percipience oidc token / exchange` — RS256 workload token minting and cloud
  IAM federation (AWS STS / GCP).
- `percipience license status / mint` — Ed25519 commercial tier license
  generation, validation, and quotas.
- `percipience worktree acquire / release` — ephemeral isolated Git worktrees
  with TTL and POSIX PID probing.
- `percipience daemon status / prune` — high-throughput native Tree-Sitter AST
  daemon client.
- `percipience tokens summary` — token savings, FinOps gross ROI, and the 15%
  rev-share performance fee.
- `percipience bot deploy / command` — GitOps PR Gatekeeper bot deployment and
  slash-command automation.
- `percipience plan dag / resolve / implement` — layerable plan dependency DAG:
  validate the graph, resolve a plan's transitive predecessor chain in
  topological order, and implement predecessors before the requested plan.

## Layerable plan DAG

Plans under `.nb/plan/` are layerable. Each `MANIFEST.yaml` and the YAML
front-matter of its `concise.md` / `detailed.md` carry a `plan_dag` block with
`layer`, `predecessors`, `successors`, and the `emits` surface (capabilities +
specs).

- A plan's **predecessors** must be implemented before the plan itself.
- A plan's **successors** consume its emitted capabilities and specs.
- The edge set is derived from `dependencies.requires` and materialized by
  `python3 .nb/plan/scripts/build_plan_dag.py`; never hand-edit `plan_dag`.
- Requesting implementation of a plan resolves the full transitive predecessor
  closure and implements every unimplemented plan before the target.
- `python3 .nb/plan/scripts/validate_dag.py` enforces predecessor existence,
  predecessor/successor symmetry, topological layer ordering, acyclicity,
  consumption-subset validity, and manifest/header parity.

## In-session slash commands

- `/refresh-context` — synchronize and refresh the active AST context when
  codebase structures change.
- `/percipience` — run the standard gatekeeper, audit, and FinOps diagnostics.

## Context injection

- The canonical AST-pruned context lives at
  `.nb/context/percipience_claude_context.md`.
- Respect the wire contracts, public APIs, and type schemas defined there.
- AST skeletons omit function bodies for token savings (60–85%). Inspect the
  specific source file when surgical refactoring or deep debugging is required.

## Security and supply chain

- Never commit secrets, tokens, private keys, or credentials.
- Deny destructive or exfiltration commands by default.
- Every heavy task ends with tests, a rulesync projection, and a Merkle seal.
