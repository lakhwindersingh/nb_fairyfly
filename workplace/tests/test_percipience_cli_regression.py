"""Pre-commit regression suite for all `percipience` CLI options and tier restrictions.

Covers:
1. Global flags (`--help`, `--version`, `help <subcommand>`).
2. Every top-level command, subcommand, and option defined in `percipience-cli`.
3. Per-tier availability and restrictions across `plan_free`, `plan_team`,
   `plan_business`, and `plan_enterprise` (including `PERCIPIENCE_PLAN` gating
   on `pack` / `layer pack`, universal availability of core commands across all
   tiers, and `commercial package` / `provision` capability matrices).
4. Negative / invalid argument validation to catch CLI parser regressions.

All potentially mutating commands (`bootstrap`, `gate`, `commercial`, `plan orchestrate`,
`plan implement`, `registry sync`, `rulesync generate/post-*`) are executed against
isolated temporary directories or `--dry-run` so pre-commit runs never dirty the
working tree.
"""

from __future__ import annotations

import json
import os
import shutil
import socket
import subprocess
import time
import urllib.request
from pathlib import Path

import pytest

REPO_ROOT = Path(__file__).resolve().parents[2]
PERCIPIENCE_BIN = REPO_ROOT / ".nb" / "bin" / "percipience"

ALL_TIERS = ["plan_free", "plan_team", "plan_business", "plan_enterprise"]
FREE_TIER_ALIASES = ["plan_free", "free"]
PAID_TIER_ALIASES = [
    "plan_team",
    "team",
    "plan_business",
    "business",
    "plan_enterprise",
    "enterprise",
]


def run_cli(
    args: list[str],
    *,
    tier: str | None = None,
    cwd: Path | None = None,
    timeout: int = 15,
) -> subprocess.CompletedProcess[str]:
    """Execute the `percipience` binary with optional `PERCIPIENCE_PLAN` override."""
    env = os.environ.copy()
    env.setdefault("PERCIPIENCE_NO_AUTO_DAEMON", "1")
    if tier is None:
        env.pop("PERCIPIENCE_PLAN", None)
    else:
        env["PERCIPIENCE_PLAN"] = tier

    return subprocess.run(
        [str(PERCIPIENCE_BIN), *args],
        cwd=str(cwd or REPO_ROOT),
        env=env,
        capture_output=True,
        text=True,
        timeout=timeout,
    )


def _seed_rulesync_workspace(dst: Path) -> None:
    """Copy minimal `.rulesync` tree into an isolated temp workspace."""
    shutil.copytree(REPO_ROOT / ".rulesync", dst / ".rulesync")


def _seed_commercial_workspace(dst: Path) -> None:
    """Populate minimal workspace inputs required by `PackagerProvisioner`."""
    (dst / ".nb" / "bin").mkdir(parents=True, exist_ok=True)
    shutil.copy2(PERCIPIENCE_BIN, dst / ".nb" / "bin" / "percipience")
    os.chmod(dst / ".nb" / "bin" / "percipience", 0o755)
    for rel in (".nb/config", ".nb/plan", ".nb/context"):
        src = REPO_ROOT / rel
        if src.exists():
            shutil.copytree(src, dst / rel, symlinks=True, dirs_exist_ok=True)


# ---------------------------------------------------------------------------
# 1. Binary presence & global CLI options
# ---------------------------------------------------------------------------


def test_binary_exists_and_global_flags():
    assert PERCIPIENCE_BIN.is_file(), f"Missing binary at {PERCIPIENCE_BIN}"

    ver = run_cli(["--version"])
    assert ver.returncode == 0
    assert "percipience" in ver.stdout.lower()

    hlp = run_cli(["--help"])
    assert hlp.returncode == 0
    for cmd in (
        "bootstrap",
        "audit",
        "gate",
        "drift",
        "parity",
        "tokens",
        "workflow",
        "commercial",
        "server",
        "test",
        "plan",
        "registry",
        "agent",
        "layer",
        "pack",
        "swarm",
        "rulesync",
    ):
        assert cmd in hlp.stdout, f"Missing top-level command '{cmd}' in --help"


@pytest.mark.parametrize(
    "subcmd_path",
    [
        ["bootstrap"],
        ["audit"],
        ["gate"],
        ["drift"],
        ["drift", "check"],
        ["drift", "report"],
        ["parity"],
        ["parity", "recalculate"],
        ["tokens"],
        ["tokens", "summary"],
        ["tokens", "reconcile"],
        ["workflow"],
        ["workflow", "state"],
        ["workflow", "replay"],
        ["commercial"],
        ["commercial", "package"],
        ["commercial", "provision"],
        ["server"],
        ["test"],
        ["plan"],
        ["plan", "orchestrate"],
        ["plan", "bundle"],
        ["plan", "dag"],
        ["plan", "resolve"],
        ["plan", "implement"],
        ["plan", "audit-headers"],
        ["registry"],
        ["registry", "sync"],
        ["agent"],
        ["agent", "quota"],
        ["layer"],
        ["layer", "pack"],
        ["layer", "apply"],
        ["pack"],
        ["swarm"],
        ["swarm", "dag"],
        ["swarm", "reflexion"],
        ["swarm", "consensus"],
        ["swarm", "cbac"],
        ["swarm", "fleet"],
        ["rulesync"],
        ["rulesync", "generate"],
        ["rulesync", "check"],
        ["rulesync", "doctor"],
        ["rulesync", "post-execution"],
        ["rulesync", "post-compression"],
        ["docs"],
        ["docs", "sync"],
    ],
)
def test_subcommand_help_available(subcmd_path: list[str]):
    res = run_cli([*subcmd_path, "--help"])
    assert res.returncode == 0, f"{subcmd_path} --help failed: {res.stderr}"


# ---------------------------------------------------------------------------
# 2. Functional regression for every CLI command & option
# ---------------------------------------------------------------------------


def _seed_bootstrap_workspace(dst: Path) -> None:
    """Create a minimal Quad-Space workspace for bootstrap --dry-run."""
    for rel in (
        ".nb/context/ledger",
        ".nb/plan/master",
        ".nb/agentic/agents",
        ".nb/bin",
        ".nb/git_hooks",
        "workplace",
    ):
        (dst / rel).mkdir(parents=True, exist_ok=True)
    shutil.copy2(PERCIPIENCE_BIN, dst / ".nb" / "bin" / "percipience")
    os.chmod(dst / ".nb" / "bin" / "percipience", 0o755)
    (dst / ".nb" / "git_hooks" / "pre-commit.sh").write_text("#!/usr/bin/env bash\nexit 0\n", encoding="utf-8")
    (dst / ".nb" / "agentic" / "agents" / "agent_manifest.yaml").write_text(
        "version: '1.0.0'\nschema_version: '3.0.0'\nmanifest_id: 'test'\nlast_updated: '2026-11-18T19:40:00Z'\n"
        "defaults:\n  token_budget_per_invocation: 18000\n  timeout_seconds: 120\n  max_retries: 3\n"
        "  fail_action: QUARANTINE_AND_HALT\n  sliding_window_tokens: 32000\n"
        "agents:\n  agent_parent_framework_architect:\n    tier: Tier_A\n    models: ['claude-3-7-sonnet']\n"
        "    token_budget: 28000\n    timeout_seconds: 300\n    capabilities: []\n    fail_action: QUARANTINE_AND_HALT\n",
        encoding="utf-8",
    )
    (dst / ".nb" / "plan" / "master" / "bootstrap_sequence.yaml").write_text(
        "version: '3.0.0'\nsequence_id: percipience_quad_space_bootstrap\ndescription: test\n"
        "phases:\n  - id: phase_1_quad_space_init\n    name: Quad-Space\n    description: test\n"
        "    idempotent: true\n    required_paths: ['.nb/context', '.nb/plan', '.nb/agentic', 'workplace']\n    action: VERIFY_AND_CREATE\n",
        encoding="utf-8",
    )


def test_bootstrap_options(tmp_path: Path):
    if (REPO_ROOT / ".nb" / "agentic" / "agents" / "agent_manifest.yaml").exists():
        target = "."
    else:
        _seed_bootstrap_workspace(tmp_path)
        target = str(tmp_path)
    res = run_cli(
        [
            "bootstrap",
            "--repo-root",
            target,
            "--dry-run",
        ]
    )
    assert res.returncode == 0, res.stderr
    assert "DRY-RUN" in res.stdout
    assert "Bootstrap Summary" in res.stdout


def test_audit_existing_and_genesis_ledger(tmp_path: Path):
    res_repo = run_cli(["audit", "--ledger", ".nb/context/ledger/context_ledger.yaml"])
    assert res_repo.returncode == 0, res_repo.stderr
    combined = res_repo.stdout + res_repo.stderr
    assert (
        "Merkle chain verified" in combined
        or "in-memory genesis" in combined
    )

    missing_ledger = tmp_path / "nonexistent_ledger.yaml"
    res_mem = run_cli(["audit", "-l", str(missing_ledger)])
    assert res_mem.returncode == 0, res_mem.stderr
    assert "In-memory genesis verified" in res_mem.stdout


def test_gate_in_isolated_workspace(tmp_path: Path):
    _seed_rulesync_workspace(tmp_path)
    # Generate projections in tmp_path so the rulesync gate inside `gate` passes
    gen = run_cli(["rulesync", "generate", "--repo-root", str(tmp_path)], cwd=tmp_path)
    assert gen.returncode == 0, gen.stderr

    res = run_cli(["gate"], cwd=tmp_path)
    assert res.returncode == 0, f"gate failed: {res.stdout}\n{res.stderr}"
    assert "ALL 7 GATEKEEPER STAGES PASSED" in res.stdout


def test_drift_all_options():
    bare = run_cli(["drift"])
    assert bare.returncode == 0
    assert "Composite 6-Vector Semantic Parity Score" in bare.stdout

    legacy = run_cli(["drift", "--enforce-gate"])
    assert legacy.returncode == 0
    assert "Gate Status: PASSED" in legacy.stdout

    chk_json = run_cli(["drift", "check", "--fail-if-below", "0.95", "--json"])
    assert chk_json.returncode == 0
    payload = json.loads(chk_json.stdout)
    assert payload["gate_status"] == "PASSED"
    assert payload["composite_score"] >= 0.95

    chk_fail = run_cli(["drift", "check", "--fail-if-below", "1.01"])
    assert chk_fail.returncode != 0

    rep_verbose = run_cli(["drift", "report", "--verbose"])
    assert rep_verbose.returncode == 0
    assert "Vector breakdown" in rep_verbose.stdout
    assert "ALIGNED_MERGE_READY" in rep_verbose.stdout

    rep_json = run_cli(["drift", "report", "--json"])
    assert rep_json.returncode == 0
    assert json.loads(rep_json.stdout)["gate_status"] == "PASSED"


def test_parity_recalculate_options(tmp_path: Path):
    sample_plan_dir = REPO_ROOT / ".nb" / "plan" / "master" / "parent-master-plan"
    if not sample_plan_dir.exists():
        sample_plan_dir = next((REPO_ROOT / ".nb" / "plan").rglob("MANIFEST.yaml")).parent

    plan_root = tmp_path / "plan_root"
    shutil.copytree(sample_plan_dir, plan_root / "master" / sample_plan_dir.name)

    res_all = run_cli(["parity", "recalculate", "--all", "--plan-root", str(plan_root)])
    assert res_all.returncode == 0, res_all.stderr
    assert "semantic parity" in res_all.stdout.lower()

    res_one = run_cli(
        [
            "parity",
            "recalculate",
            "--plan-dir",
            str(sample_plan_dir),
        ]
    )
    assert res_one.returncode == 0, res_one.stderr


def test_tokens_options(tmp_path: Path):
    summary = run_cli(["tokens", "summary"])
    assert summary.returncode == 0
    assert "Token FinOps Summary" in summary.stdout

    proj = REPO_ROOT / ".nb" / "context" / "ledger" / "token_savings_ledger.yaml"
    act = REPO_ROOT / ".nb" / "context" / "ledger" / "agent_token_consumption.yaml"
    if not proj.exists():
        proj = tmp_path / "token_savings_ledger.yaml"
        proj.write_text(
            "version: 1.0.0\nlast_updated: '2026-11-19T00:50:00.000Z'\nperformance_rev_share_pct: 15.0\n"
            "summary:\n  total_events: 1\n  total_uncompressed_tokens: 1000\n  total_pruned_tokens: 300\n"
            "  total_tokens_saved: 700\n  average_reduction_pct: 70.0\n  total_gross_savings_usd: 0.01\n"
            "  total_rev_share_fee_usd: 0.0015\n  total_net_savings_usd: 0.0085\nevents: []\n",
            encoding="utf-8",
        )
    if not act.exists():
        act = tmp_path / "agent_token_consumption.yaml"
        act.write_text(
            "version: '1.0.0'\nledger_type: agent_token_consumption\nlast_updated: '2026-11-19T00:50:00.000Z'\n"
            "total_actual_consumption:\n  total_events: 1\n  total_consumed_tokens: 300\n  total_cost_usd: 0.001\n"
            "consumption_records: []\n",
            encoding="utf-8",
        )

    reconcile = run_cli(
        [
            "tokens",
            "reconcile",
            "--projected",
            str(proj),
            "--actual",
            str(act),
        ]
    )
    assert reconcile.returncode == 0, reconcile.stderr
    assert "FinOps Status" in reconcile.stdout


def test_workflow_options(tmp_path: Path):
    wf_ledger = REPO_ROOT / ".nb" / "context" / "ledger" / "agent_workflow_state.yaml"
    if not wf_ledger.exists():
        wf_ledger = tmp_path / "agent_workflow_state.yaml"
        wf_ledger.write_text(
            "version: '1.0.0'\nledger_type: agent_workflow_state\nlast_updated: '2026-11-19T00:50:00.000Z'\n"
            "active_runs: 0\ncompleted_runs: 0\nruns: []\n",
            encoding="utf-8",
        )

    state = run_cli(["workflow", "state", "--ledger", str(wf_ledger)])
    assert state.returncode == 0, state.stderr
    assert "Total Tracked Runs" in state.stdout

    replay = run_cli(
        [
            "workflow",
            "replay",
            "--workflow",
            "pr_gatekeeper",
            "--step",
            "nonexistent_step",
            "--input-hash",
            "sha256:0000",
            "--ledger",
            str(wf_ledger),
        ]
    )
    assert replay.returncode == 0, replay.stderr
    assert "Replay" in replay.stdout


def test_test_command_options():
    for tier in ("all", "free", "team", "business", "enterprise"):
        res = run_cli(["test", "--tier", tier, "--ai-triage"])
        assert res.returncode == 0, f"test --tier {tier} failed: {res.stderr}"
        assert f"Tier: {tier}" in res.stdout
        assert "AI Triage: true" in res.stdout


def test_plan_all_subcommands_and_options(tmp_path: Path):
    sample_plan_dir = REPO_ROOT / ".nb" / "plan" / "master" / "parent-master-plan"
    if not sample_plan_dir.exists():
        sample_plan_dir = next((REPO_ROOT / ".nb" / "plan").rglob("MANIFEST.yaml")).parent

    orch_out = tmp_path / "orchestrator_state.json"
    orch = run_cli(
        [
            "plan",
            "orchestrate",
            "--plan-dir",
            str(sample_plan_dir),
            "--output",
            str(orch_out),
        ]
    )
    assert orch.returncode == 0, orch.stderr
    assert orch_out.is_file()

    bundle = run_cli(["plan", "bundle", "--plan-dir", str(sample_plan_dir)])
    assert bundle.returncode == 0
    assert "sealed" in bundle.stdout.lower()

    dag_val = run_cli(["plan", "dag", "--plan-root", ".nb/plan", "--validate-only"])
    assert dag_val.returncode == 0, dag_val.stderr
    assert "Plan DAG valid" in dag_val.stdout

    dag_json = run_cli(["plan", "dag", "--plan-root", ".nb/plan", "--json"])
    assert dag_json.returncode == 0
    dag_data = json.loads(dag_json.stdout)
    assert "nodes" in dag_data and len(dag_data["nodes"]) > 0
    target_plan_id = list(dag_data["nodes"].keys())[-1]

    resolve = run_cli(
        [
            "plan",
            "resolve",
            target_plan_id,
            "--plan-root",
            ".nb/plan",
            "--json",
            "--pending-only",
        ]
    )
    assert resolve.returncode == 0, resolve.stderr
    assert isinstance(json.loads(resolve.stdout), list)

    ledger_path = tmp_path / "plan_dag_ledger.json"
    impl = run_cli(
        [
            "plan",
            "implement",
            target_plan_id,
            "--plan-root",
            ".nb/plan",
            "--dry-run",
            "--ledger",
            str(ledger_path),
            "--json",
        ]
    )
    assert impl.returncode == 0, impl.stderr
    impl_json = json.loads(impl.stdout)
    assert impl_json["target"] == target_plan_id
    assert impl_json["dry_run"] is True
    assert not ledger_path.exists()

    audit_hdrs = run_cli(["plan", "audit-headers", "--plan-root", ".nb/plan", "--json"])
    assert audit_hdrs.returncode == 0, audit_hdrs.stderr
    audit_json = json.loads(audit_hdrs.stdout)
    assert audit_json["uniform"] is True
    assert audit_json["total_plans"] >= 2

    # Non-uniform plan (e.g., missing plan_dag or autonomous_execution) must be rejected
    bad_root = tmp_path / "bad_plan_root"
    bad_plan = bad_root / "l1" / "non-uniform"
    bad_plan.mkdir(parents=True)
    (bad_plan / "MANIFEST.yaml").write_text(
        "schema_version: '3.0.0'\nplan_id: non_uniform\nmaturity:\n  stage: planned\n  implementation_status: draft\n  test_coverage: 0\n  production_ready: false\nsemantic_parity:\n  composite_score: 0.99\n  vectors: {}\nplan_dag:\n  layer: 0\n  predecessors: []\n  successors: []\n  emits: { capabilities: [], specs: [] }\n",
        encoding="utf-8",
    )
    (bad_plan / "detailed.md").write_text(
        "---\nplan_id: non_uniform\nmaturity:\n  stage: planned\n  implementation_status: draft\n  test_coverage: 0\n  production_ready: false\nsemantic_parity:\n  composite_score: 0.99\n  vectors: {}\nautonomous_execution:\n  orchestrator_agent: a\n  execution_engine: dynamic_dag\n  worktree_isolation: true\n  max_healing_loops: 3\n  handoff_protocol: hmac_sha256_attested\n  anti_drift_gate: true\n---\n# Non-uniform\n",
        encoding="utf-8",
    )
    bad_audit = run_cli(["plan", "audit-headers", "--plan-root", str(bad_root)])
    assert bad_audit.returncode != 0
    assert "PLAN_HEADER_NON_UNIFORM" in bad_audit.stderr
    assert "ACTION_REQUIRED" in bad_audit.stdout

    # Forced evaluation on `plan dag` must also block non-uniform headers
    bad_dag = run_cli(["plan", "dag", "--plan-root", str(bad_root), "--validate-only"])
    assert bad_dag.returncode != 0
    assert "PLAN_HEADER_NON_UNIFORM" in bad_dag.stderr


def test_registry_sync_in_isolated_workspace(tmp_path: Path):
    agents_dir = tmp_path / ".nb" / "agentic" / "custom" / "agents"
    workflows_dir = tmp_path / ".nb" / "agentic" / "workflows"
    agents_dir.mkdir(parents=True, exist_ok=True)
    workflows_dir.mkdir(parents=True, exist_ok=True)
    (agents_dir / "agent_plan_viability_auditor.yaml").write_text(
        "name: agent_plan_viability_auditor\n", encoding="utf-8"
    )
    (agents_dir / "agent_registry_synchronizer.yaml").write_text(
        "name: agent_registry_synchronizer\n", encoding="utf-8"
    )
    (workflows_dir / "sample_workflow.yaml").write_text("name: sample_workflow\n", encoding="utf-8")

    res = run_cli(["registry", "sync", "--repo-root", str(tmp_path)])
    assert res.returncode == 0, res.stderr
    assert "Multi-LLM projection materialized" in res.stdout


def test_agent_quota_within_and_over_budget(tmp_path: Path):
    manifest = REPO_ROOT / ".nb" / "agentic" / "agents" / "agent_manifest.yaml"
    if not manifest.exists():
        manifest = tmp_path / "agent_manifest.yaml"
        manifest.write_text(
            "version: '1.0.0'\nschema_version: '3.0.0'\nmanifest_id: 'test'\nlast_updated: '2026-11-18T19:40:00Z'\n"
            "defaults:\n  token_budget_per_invocation: 18000\n  timeout_seconds: 120\n  max_retries: 3\n"
            "  fail_action: QUARANTINE_AND_HALT\n  sliding_window_tokens: 32000\n"
            "agents:\n  agent_parent_framework_architect:\n    tier: Tier_A\n    models: ['claude-3-7-sonnet']\n"
            "    token_budget: 28000\n    timeout_seconds: 300\n    capabilities: []\n    fail_action: QUARANTINE_AND_HALT\n",
            encoding="utf-8",
        )

    ok = run_cli(
        [
            "agent",
            "quota",
            "--agent",
            "agent_parent_framework_architect",
            "--tokens",
            "1000",
            "--manifest",
            str(manifest),
        ]
    )
    assert ok.returncode == 0, ok.stderr
    assert "Quota check PASSED" in ok.stdout

    over = run_cli(
        [
            "agent",
            "quota",
            "--agent",
            "agent_parent_framework_architect",
            "--tokens",
            "999999999",
            "--manifest",
            str(manifest),
        ]
    )
    assert over.returncode != 0


def test_swarm_all_subcommands():
    for args, expected in (
        (["swarm", "dag", "--action", "exec"], "DAG execution completed"),
        (["swarm", "reflexion"], "Self-reflection check PASSED"),
        (["swarm", "consensus", "--proposal", "test_prop"], "Quorum Attestation ACHIEVED"),
        (["swarm", "cbac"], "CBAC Token minted"),
        (["swarm", "fleet", "--simulate-pulse"], "Fleet status OK"),
    ):
        res = run_cli(args)
        assert res.returncode == 0, f"{args} failed: {res.stderr}"
        assert expected in res.stdout


def test_rulesync_all_subcommands(tmp_path: Path):
    doc = run_cli(["rulesync", "doctor", "--repo-root", "."])
    assert doc.returncode == 0, doc.stderr
    assert "Status: READY" in doc.stdout

    chk = run_cli(
        [
            "rulesync",
            "check",
            "--targets",
            "*",
            "--features",
            "*",
            "--repo-root",
            ".",
        ]
    )
    assert chk.returncode == 0, chk.stderr

    gen_dry = run_cli(
        [
            "rulesync",
            "generate",
            "--targets",
            "claude,gemini",
            "--features",
            "rules",
            "--dry-run",
            "--repo-root",
            ".",
        ]
    )
    assert gen_dry.returncode == 0, gen_dry.stderr

    _seed_rulesync_workspace(tmp_path)
    for sub in (
        ["rulesync", "generate", "--targets", "*", "--features", "*", "--repo-root", str(tmp_path)],
        ["rulesync", "post-execution", "--repo-root", str(tmp_path)],
        ["rulesync", "post-compression", "--repo-root", str(tmp_path)],
    ):
        res = run_cli(sub, cwd=tmp_path)
        assert res.returncode == 0, f"{sub} failed: {res.stderr}"


def test_server_binds_and_serves_tiers():
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]

    proc = subprocess.Popen(
        [str(PERCIPIENCE_BIN), "server", "--bind", f"127.0.0.1:{port}"],
        cwd=str(REPO_ROOT),
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    try:
        data = None
        for _ in range(80):
            if proc.poll() is not None:
                break
            try:
                with urllib.request.urlopen(
                    f"http://127.0.0.1:{port}/api/commercial/tiers", timeout=0.5
                ) as resp:
                    data = json.loads(resp.read().decode("utf-8"))
                    break
            except Exception:
                time.sleep(0.05)
        if data is None:
            stderr = proc.stderr.read() if proc.stderr else ""
            pytest.fail(f"Server did not respond on /api/commercial/tiers (rc={proc.poll()}, stderr={stderr!r})")
        tier_ids = {t["tier"] for t in data["tiers"]}
        assert tier_ids == {"plan_free", "plan_team", "plan_business", "plan_enterprise"}
    finally:
        proc.terminate()
        proc.wait(timeout=5)


# ---------------------------------------------------------------------------
# 3. Tier availability & restriction regression matrix
# ---------------------------------------------------------------------------


@pytest.mark.parametrize("tier", FREE_TIER_ALIASES)
def test_tier_free_denies_pack_and_layer_pack(tier: str):
    res_pack = run_cli(["pack", "--plan", "test_plan"], tier=tier)
    assert res_pack.returncode != 0
    assert "Access Denied" in res_pack.stdout
    assert "Free Tier" in res_pack.stdout

    res_layer_pack = run_cli(
        [
            "layer",
            "pack",
            "--plan",
            ".nb/plan/master/parent-master-free-plan/detailed.md",
            "--output",
            "out.nbpack",
        ],
        tier=tier,
    )
    assert res_layer_pack.returncode != 0
    assert "Access Denied" in res_layer_pack.stdout
    assert "Free Tier" in res_layer_pack.stdout


@pytest.mark.parametrize("tier", [*PAID_TIER_ALIASES, None])
def test_tier_paid_and_default_allow_pack_and_layer_pack(tier: str | None):
    res_pack = run_cli(["pack", "--plan", "test_plan"], tier=tier)
    assert res_pack.returncode == 0, f"pack denied on tier={tier}: {res_pack.stdout}"
    assert "Plan distribution sealed successfully" in res_pack.stdout

    res_layer_pack = run_cli(
        [
            "layer",
            "pack",
            "--plan",
            ".nb/plan/master/parent-master-free-plan/detailed.md",
            "--output",
            "out.nbpack",
        ],
        tier=tier,
    )
    assert res_layer_pack.returncode == 0, f"layer pack denied on tier={tier}: {res_layer_pack.stdout}"
    assert "Layer packed into sealed envelope successfully" in res_layer_pack.stdout


@pytest.mark.parametrize("tier", ALL_TIERS)
def test_tier_ungated_commands_available_across_all_tiers(tier: str, tmp_path: Path):
    """Core commands remain available on every tier (free, team, business, enterprise)."""
    wf_ledger = REPO_ROOT / ".nb" / "context" / "ledger" / "agent_workflow_state.yaml"
    if not wf_ledger.exists():
        wf_ledger = tmp_path / "agent_workflow_state.yaml"
        wf_ledger.write_text(
            "version: '1.0.0'\nledger_type: agent_workflow_state\nlast_updated: '2026-11-19T00:50:00.000Z'\n"
            "active_runs: 0\ncompleted_runs: 0\nruns: []\n",
            encoding="utf-8",
        )

    if (REPO_ROOT / ".nb" / "agentic" / "agents" / "agent_manifest.yaml").exists():
        bootstrap_root = "."
    else:
        _seed_bootstrap_workspace(tmp_path)
        bootstrap_root = str(tmp_path)

    commands = [
        ["audit"],
        ["drift", "check", "--fail-if-below", "0.95"],
        ["tokens", "summary"],
        ["workflow", "state", "--ledger", str(wf_ledger)],
        ["plan", "dag", "--validate-only"],
        ["layer", "apply", "--pack", "dummy.nbpack", "--in-memory-only"],
        ["swarm", "reflexion"],
        ["rulesync", "check"],
        ["test", "--tier", tier.replace("plan_", "")],
        ["bootstrap", "--repo-root", bootstrap_root, "--dry-run"],
    ]
    for args in commands:
        res = run_cli(args, tier=tier)
        assert res.returncode == 0, (
            f"Command {args} unexpectedly failed on tier={tier}: "
            f"stdout={res.stdout!r} stderr={res.stderr!r}"
        )


@pytest.mark.parametrize(
    "tier,expected_caps",
    [
        (
            "free",
            {
                "max_seats": 1,
                "max_worktrees": 1,
                "allows_custom_agents": False,
                "allows_sealed_nbpack": False,
                "allows_multi_cloud": False,
            },
        ),
        (
            "team",
            {
                "max_seats": 15,
                "max_worktrees": 5,
                "allows_custom_agents": True,
                "allows_sealed_nbpack": False,
                "allows_multi_cloud": False,
            },
        ),
        (
            "business",
            {
                "max_seats": 50,
                "max_worktrees": 20,
                "allows_custom_agents": True,
                "allows_sealed_nbpack": True,
                "allows_multi_cloud": False,
            },
        ),
        (
            "enterprise",
            {
                "max_seats": 4294967295,
                "max_worktrees": 4294967295,
                "allows_custom_agents": True,
                "allows_sealed_nbpack": True,
                "allows_multi_cloud": True,
            },
        ),
    ],
)
def test_commercial_package_and_provision_tier_capabilities(
    tier: str, expected_caps: dict, tmp_path: Path
):
    _seed_commercial_workspace(tmp_path)

    pkg = run_cli(
        [
            "commercial",
            "package",
            "--tier",
            tier,
            "--tenant",
            "tenant_regression",
            "--target",
            "vscode",
        ],
        cwd=tmp_path,
    )
    assert pkg.returncode == 0, f"commercial package failed for {tier}: {pkg.stderr}"

    prov = run_cli(
        [
            "commercial",
            "provision",
            "--tier",
            tier,
            "--tenant",
            "tenant_regression",
            "--target",
            "intellij",
        ],
        cwd=tmp_path,
    )
    assert prov.returncode == 0, f"commercial provision failed for {tier}: {prov.stderr}"

    vscode_lic = (
        tmp_path
        / "workplace"
        / "modules"
        / "mod_vscode_extension"
        / "percipience_runtime"
        / "tenant_license.json"
    )
    intellij_lic = (
        tmp_path
        / "workplace"
        / "modules"
        / "mod_intellij_plugin"
        / "src"
        / "main"
        / "resources"
        / "percipience"
        / "tenant_license.json"
    )
    for lic_path in (vscode_lic, intellij_lic):
        assert lic_path.is_file(), f"Missing {lic_path}"
        lic = json.loads(lic_path.read_text(encoding="utf-8"))
        assert lic["tier"] == tier
        for key, val in expected_caps.items():
            assert lic["capabilities"][key] == val, f"{tier} mismatch on {key}"


# ---------------------------------------------------------------------------
# 4. Negative / invalid CLI argument tests
# ---------------------------------------------------------------------------


@pytest.mark.parametrize(
    "bad_args",
    [
        ["nonexistent-subcommand"],
        ["drift", "check", "--unknown-flag"],
        ["agent", "quota", "--agent", "only_agent"],  # missing --tokens
        ["workflow", "replay", "--workflow", "w"],  # missing --step, --input-hash
        ["commercial", "package", "--target", "invalid_target"],
        ["plan", "resolve"],  # missing positional <PLAN>
    ],
)
def test_invalid_cli_arguments_rejected(bad_args: list[str]):
    res = run_cli(bad_args)
    assert res.returncode != 0
