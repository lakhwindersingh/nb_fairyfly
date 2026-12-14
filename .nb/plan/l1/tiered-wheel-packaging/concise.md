---
plan_type: "layerable_domain_plan"
plan_id: "domain_tiered_wheel_packaging"
name: "Multi-Tier Rust Binary, Crate & Polyglot Packaging Architecture Plan"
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
      capabilities: [CAP-08, CAP-16, CAP-37]
      specs: [.nb/context/contracts/master_parent_framework_contract.yaml]
  successors: []
  emits:
    capabilities: [automated_distribution_via_github_releases_crates_io_and_private_registries, automated_multi_tier_rust_static_binary_compilation, build_time_feature_gating_via_cargo_features, optional_polyglot_pyo3_maturin_wheels_and_napi_node_js_modules, self_contained_asset_embedding_via_rust_embed, sha_256_merkle_block_sealing_for_built_binary_and_crate_artifacts, universal_cross_platform_targets]
    specs: [.nb/context/contracts/wheel_attestation_schema.json, .nb/context/contracts/wheel_tier_spec_contract.yaml, .nb/context/rules/licensing_boundary_invariants.md, .nb/context/rules/wheel_signing_attestations.md]
---

# Layerable Context Engineering Plan: Multi-Tier Rust Binary, Crate & Polyglot Packaging Space (Concise Plan)

### Executive Overview & Domain Grounding

This plan defines the **Multi-Tier Rust Binary, Crate and Polyglot Packaging Subsystem** for Percipience. It establishes automated compilation, build-time feature exclusion, cryptographic Merkle state sealing, and cross-platform distribution for single static binaries (`./percipience`), Cargo crates, and optional polyglot bindings (Python wheels via PyO3/maturin, Node via NAPI-RS) across the 4 commercial tiers: Free Community, Team, Business, and Enterprise Dedicated.

```mermaid
graph TD
  SourceCode["Percipience Cargo Workspace (crates/*)"] --> BuildMatrix["Cargo Feature Builder (cargo build --release)"]
  BuildMatrix --> FilterFree["Feature Gate: tier_free"]
  BuildMatrix --> FilterTeam["Feature Gate: tier_team"]
  BuildMatrix --> FilterBiz["Feature Gate: tier_business"]
  BuildMatrix --> FilterEnt["Feature Gate: tier_enterprise"]

  FilterFree --> BinFree["percipience (Free: Static Musl / Darwin / Win)"]
  FilterTeam --> BinTeam["percipience (Team: Multi-Worktree Binary)"]
  FilterBiz --> BinBiz["percipience (Business: Encrypted Enclave Binary)"]
  FilterEnt --> BinEnt["percipience (Enterprise: Distributed Swarm Binary)"]

  BinFree --> PublicRelease["GitHub Releases / curl installer / crates.io"]
  BinTeam --> PrivateTeam["Team Cloudsmith / S3 Gateway"]
  BinBiz --> PrivateBiz["Enterprise Artifact Registry (AWS / GCP)"]
  BinEnt --> AirGapped["Air-Gapped Private VPC / Artifactory"]
```

---

## 1. Tier Feature Exclusion & Capability Matrix

| Feature / Engine Capability | Free Community (`tier_free`) | Team Tier (`tier_team`) | Business Tier (`tier_business`) | Enterprise Dedicated (`tier_enterprise`) |
| :--- | :---: | :---: | :---: | :---: |
| **Cargo Feature Flag** | `--features tier_free` | `--features tier_team` | `--features tier_business` | `--features tier_enterprise` |
| **Binary Artifact Size** | $< 12\text{ MB}$ (Stripped) | $< 14\text{ MB}$ (Stripped) | $< 16\text{ MB}$ (Stripped) | $< 20\text{ MB}$ (Stripped) |
| **AST Token Pruner & Merkle Engine** | ✅ Included | ✅ Included | ✅ Included | ✅ Included |
| **Autonomous CI/CD & Gatekeeper** | ✅ Included | ✅ Included | ✅ Included | ✅ Included |
| **Basic Platform Tools Exposure** | ❌ Excluded (Gatekeeper only) | ❌ Excluded (Gatekeeper only) | ✅ Exposed | ✅ Exposed |
| **Worktree Leasing Engine** | ❌ Excluded | ✅ Included (5 leases) | ✅ Included (20 leases) | ✅ Unlimited Distributed |
| **Custom Agent Creation SDK** | ❌ Excluded | ✅ Included | ✅ Included | ✅ Included |
| **Encrypted NBPack Compiler** | ❌ Excluded | ❌ Excluded | ✅ Included (AES-256) | ✅ Included (RAM Enclave) |
| **Multi-Tenant Gateway Provisioner** | ❌ Excluded | ❌ Excluded | ✅ Included | ✅ Included |
| **Swarm Triad Orchestrator** | ❌ Excluded | ❌ Excluded | ❌ Excluded | ✅ Included (Redis Redlock) |
| **Private VPC Enclave & WORM Egress** | ❌ Excluded | ❌ Excluded | ❌ Excluded | ✅ Included (S3/GCS WORM) |
| **User Plan Storage Model** | Plaintext Only | Plaintext Only | AES-256 `.nbpack` | RAM Enclave Zero-Disk |

---

## 2. Binary Target Standards & Entry Points

### 2.1. Compilation Targets
- `aarch64-apple-darwin` (macOS Apple Silicon)
- `x86_64-apple-darwin` (macOS Intel)
- `x86_64-unknown-linux-musl` (Linux Static Musl - zero libc dependency)
- `aarch64-unknown-linux-musl` (Linux ARM64 / Graviton)
- `x86_64-pc-windows-msvc` (Windows Static Binary .exe)

### 2.2. Standard Entry Point
The single static executable `./percipience` serves as the universal command-line interface:
```bash
./percipience [gate|audit|cicd|validate|tokens|security|plan|layer]
```
The binary dynamically verifies its embedded license signature, quota limits, and active feature gates on startup.

---

## 3. Build & Packaging Architecture

### 3.1. Build & Release Pipeline
1. **Cargo Workspace Compilation**: `cargo build --release --target <target> --features <tier_feature>`.
2. **Binary Stripping & Optimization**: `strip target/<target>/release/percipience` with LTO enabled.
3. **Embedded Schema Verification**: `rust-embed` embeds verified wire contracts and default configs into the binary.
4. **Cryptographic Merkle Sealing**: Computes SHA-256 hash of output binaries and seals block into `context_ledger.yaml`.
5. **Polyglot Wheel Scaffolding**: Runs `maturin build --release` when Python interop bindings (`pyo3`) are requested.

---

## 4. Binary Installation & Distribution

```bash
# 1. One-line Native Installer (Auto-detects OS and Architecture)
curl -fsSL https://get.percipience.ai | sh

# 2. Cargo Install (Direct from crates.io)
cargo install percipience-cli

# 3. Download Platform Binary Release
curl -LO https://github.com/neutronbinary/percipience/releases/latest/download/percipience-$(uname -s | tr '[:upper:]' '[:lower:]')-$(uname -m)
chmod +x percipience-* && mv percipience-* /usr/local/bin/percipience

# 4. Optional Python Polyglot Wheel
pip install percipience
```
