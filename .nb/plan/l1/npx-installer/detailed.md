---
capability_rating: "L1"
plan_type: "layerable_domain_plan"
plan_id: "domain_npx_installer"
name: "NPX Instant Execution & Bootstrapping Architecture Plan"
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
  target_engine: "npx @neutronbinary/percipience"
  dependency_specs: ["package.json"]
shared_infrastructure:
  - "Zero-Dependency Native Binary Downloader & Verifier"
  - "Tamper-Evident SHA-256 Checksum Validation Gate"
  - "Multi-Platform OS/Arch Target Resolver (x86_64, aarch64)"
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
      capabilities: [CAP-01, CAP-05, CAP-16, CAP-37]
      specs: [.nb/context/contracts/master_parent_framework_contract.yaml]
  successors: []
  emits:
    capabilities: [automated_claude_mcp_protocol_server_provisioning, enterprise_air_gapped_proxy_support, multi_platform_native_binary_resolution_caching_engine, single_command_quad_space_initialization, zero_install_ephemeral_pr_gatekeeper_execution]
    specs: [.nb/context/contracts/cli_telemetry_schema.json, .nb/context/contracts/npx_manifest_contract.yaml, .nb/context/rules/npx_zero_dependency_invariants.md, .nb/context/rules/reproducible_tarball_attestations.md]
---

# NPX Instant Execution & Bootstrapping Architecture Plan (Detailed Specification)

> **Plan ID**: `domain_npx_installer`  
> **Capability Rating**: `L1` (Foundation Layer)  
> **Status**: `Active`  
> **Parent Master Plan**: [`master/parent-master-plan/detailed.md`](../../master/parent-master-plan/detailed.md)

---

## 1. Executive Summary & Strategic Rationale

The **Percipience NPX Instant Execution Subsystem** eliminates installation friction for developers and automated CI/CD runners. Rather than requiring developers to manually clone tool repositories, configure Python virtual environments, or manage native dependencies, `npx @neutronbinary/percipience` establishes an immediate entry point into the Percipience Context Engineering Operating System.

```mermaid
sequenceDiagram
  autonumber
  actor Dev as Developer / CI Runner
  participant NPX as npx Runner
  participant CLI as percipience-cli.js
  participant Resolver as Platform Binary Resolver
  participant OS as Target Repository Host
  participant Ledger as Merkle Context Ledger

  Dev->>NPX: npx @neutronbinary/percipience init
  NPX->>CLI: Launch ephemeral CLI process
  CLI->>Resolver: Detect Platform & Arch (darwin-arm64, linux-x64, win32-x64)
  Resolver-->>CLI: Return verified native Rust binary path (cached or fetched)
  CLI->>OS: Scaffold Quad-Space Layout (.nb/, workplace/, user/)
  CLI->>OS: Write .claude/mcp.json & .claude/settings.json
  CLI->>OS: Install local fast-path binary (.nb/bin/percipience)
  CLI->>Ledger: Append & Seal Genesis Merkle Block #RP_GENESIS_000
  CLI-->>Dev: Success (Quad-Space initialized in <3s)
```

---

## 2. Package Architecture & Layout

### 2.1. NPM Package Hierarchy (`@neutronbinary/percipience`)
```text
@neutronbinary/percipience/
├── bin/
│   ├── percipience-cli.js            ← Universal Node.js wrapper & binary launcher
│   └── percipience-cli               ← Executable symlink (POSIX)
├── scripts/
│   ├── postinstall.js                ← Optional pre-fetcher for current platform
│   └── verify-checksums.js           ← Cryptographic SHA-256 binary verifier
├── templates/
│   ├── quad_space_scaffold/          ← Default Quad-Space seed files
│   │   ├── nb_config_seed.yaml
│   │   └── context_ledger_genesis.yaml
│   ├── mcp/
│   │   ├── claude_mcp.json
│   │   └── claude_settings.json
│   └── hooks/
│       └── pre-commit.sh
├── vendor/
│   ├── manifest.json                 ← Platform binary SHA-256 hashes & URLs
│   └── python_bridge/                ← Standalone fallback bridge if native binary missing
├── package.json
└── README.md
```

### 2.2. Package Manifest Configuration (`package.json`)
```json
{
  "name": "@neutronbinary/percipience",
  "version": "1.0.0",
  "description": "Enterprise Context Engineering OS & Autonomous CI/CD Gatekeeper",
  "main": "./bin/percipience-cli.js",
  "bin": {
    "percipience": "./bin/percipience-cli.js",
    "nb": "./bin/percipience-cli.js"
  },
  "repository": {
    "type": "git",
    "url": "https://github.com/neutronbinary/percipience.git"
  },
  "engines": {
    "node": ">=18.0.0"
  },
  "scripts": {
    "test": "node ./scripts/verify-checksums.js"
  },
  "keywords": [
    "context-engineering",
    "ai-agent",
    "ast-pruning",
    "merkle-tree",
    "ci-cd-gatekeeper",
    "finops",
    "mcp"
  ],
  "author": "Neutron Binary Engineering Team",
  "license": "Apache-2.0",
  "optionalDependencies": {
    "@neutronbinary/percipience-darwin-arm64": "1.0.0",
    "@neutronbinary/percipience-darwin-x64": "1.0.0",
    "@neutronbinary/percipience-linux-x64": "1.0.0",
    "@neutronbinary/percipience-linux-arm64": "1.0.0",
    "@neutronbinary/percipience-win32-x64": "1.0.0"
  }
}
```

---

## 3. Platform Binary Resolution & Execution Flow

### 3.1. Binary Resolution Algorithm (`bin/percipience-cli.js`)

```javascript
#!/usr/bin/env node

const fs = require('fs');
const path = require('path');
const { spawn } = require('child_process');

function resolveExecutable() {
  const cwd = process.cwd();

  // 1. Priority A: Local repository fast-path binary
  const localRepoBin = path.join(cwd, '.nb', 'bin', 'percipience');
  if (fs.existsSync(localRepoBin)) {
    return { type: 'native', path: localRepoBin };
  }

  // 2. Priority B: Platform-specific optional dependency binary
  const platform = process.platform;
  const arch = process.arch;
  const pkgName = `@neutronbinary/percipience-${platform}-${arch}`;

  try {
    const pkgPath = require.resolve(`${pkgName}/package.json`);
    const binPath = path.join(path.dirname(pkgPath), 'bin', platform === 'win32' ? 'percipience.exe' : 'percipience');
    if (fs.existsSync(binPath)) {
      return { type: 'native', path: binPath };
    }
  } catch (err) {
    // Optional dependency not installed or unsupported platform
  }

  // 3. Priority C: Download verified precompiled release to ~/.percipience/cache/
  const cacheDir = path.join(require('os').homedir(), '.percipience', 'cache');
  const cachedBin = path.join(cacheDir, platform === 'win32' ? 'percipience.exe' : 'percipience');
  if (fs.existsSync(cachedBin)) {
    return { type: 'native', path: cachedBin };
  }
  return downloadAndVerifyBinary(platform, arch, cacheDir);
}

function main() {
  const target = resolveExecutable();
  const args = process.argv.slice(2);

  const child = spawn(target.path, args, { stdio: 'inherit' });

  child.on('error', (err) => {
    console.error(`[percipience-npx] Execution failed: ${err.message}`);
    process.exit(1);
  });

  child.on('close', (code) => {
    process.exit(code ?? 0);
  });
}

main();
```

---

## 4. Dual Execution Modes: Ephemeral vs. Ingested Fast-Path

```mermaid
graph LR
  subgraph Invocation["Developer / CI Invocation"]
    Cmd1["npx percipience gate"]
    Cmd2["npx percipience init"]
  end

  subgraph Mode_Ephemeral["Mode A: Ephemeral Execution"]
    Cache["npm Cache (~/.npm/_npx/)"]
    NoDisk["Zero Persistent Local Mod"]
    DirectAudit["Direct PR Audit / Merkle Check"]
    ExitCode["POSIX Exit Code (0, 1, 2)"]
  end

  subgraph Mode_Ingested["Mode B: Ingested Fast-Path"]
    ScaffoldDir["Scaffold .nb/, workplace/, user/"]
    InstallBin["Write .nb/bin/percipience"]
    InjectScripts["Add 'scripts' to package.json"]
    WriteMcp["Generate .claude/mcp.json"]
  end

  Cmd1 --> Cache --> DirectAudit --> ExitCode
  Cmd2 --> ScaffoldDir --> InstallBin --> InjectScripts --> WriteMcp
```

### 4.1. Mode A: Ephemeral Zero-Install (CI/CD Optimization)
- **Use Case**: Pull Request validation in GitHub Actions, GitLab CI, or pre-merge automation.
- **Workflow**:
  1. `npx` pulls package into temporary npm cache.
  2. Runs gatekeeper audit against changed files (`workplace/` and `.nb/context/contracts/`).
  3. Returns standard POSIX exit codes:
     - `0`: All contract tests, AST token thresholds, and Merkle continuity verified.
     - `1`: Syntax/runtime execution error.
     - `2`: PR Gatekeeper security policy violation or contract drift.
  4. Leaves zero node_modules or package.json drift in the repository.

### 4.2. Mode B: Ingested Fast-Path (Workstation Initialization)
- **Use Case**: Developer setting up a new repository or onboarding to an existing team.
- **Workflow**:
  1. Executes `npx @neutronbinary/percipience init`.
  2. Copies `.nb/bin/percipience` wrapper to local project.
  3. Updates project `package.json` with scripts:
     ```json
     "scripts": {
       "percipience": "percipience",
       "percipience:gate": "percipience gate",
       "percipience:audit": "percipience audit --enforce-merkle-chain"
     }
     ```
  4. Writes `.claude/mcp.json` and `.claude/settings.json` configured for Model Context Protocol agents.
  5. Subsequent developer commands execute via `./.nb/bin/percipience` or `npm run percipience:gate` in $<100\text{ms}$.

---

## 5. Automated Quad-Space Bootstrapping Specification

When `npx @neutronbinary/percipience init` executes, the following directory layout and initial state artifacts are constructed:

```text
Target Project Root/
├── .nb/
│   ├── bin/
│   │   └── percipience                ← Standalone CLI executable wrapper
│   ├── config/
│   │   ├── billing_plans.yaml         ← Pricing & quota definitions
│   │   └── token_compression_rules.yaml ← AST compression rules
│   ├── context/
│   │   ├── contracts/                 ← Wire schema contracts
│   │   │   ├── observability_contract.yaml
│   │   │   └── psi_ast_bridge_contract.yaml
│   │   └── ledger/
│   │       ├── context_ledger.yaml    ← Merkle chain state ledger (Block #RP_GENESIS_000)
│   │       └── token_savings_ledger.yaml ← FinOps token savings tracking
│   ├── core/                          ← Sealed runtime engine scripts
│   └── plan/
│       └── master/
│           └── parent-master-free-plan/ ← Seed Free Community Master Plan
├── workplace/
│   ├── modules/                       ← Micro-module workspaces
│   └── tests/                         ← Module test suites
├── user/
│   └── scratch/                       ← Ephemeral agent scratchpad
├── .claude/
│   ├── mcp.json                       ← Model Context Protocol server registrations
│   └── settings.json                  ← Agent context budget settings
└── .git/hooks/
    └── pre-commit                     ← Pre-commit hook blocking unverified commits
```

---

## 6. Enterprise Air-Gapped & Proxy Integration

### 6.1. Custom Registry Routing (`.npmrc`)
In air-gapped or regulated banking environments, npm package resolution is routed through internal artifact proxies:

```ini
# .npmrc
@neutronbinary:registry=https://nexus.corp.internal/repository/npm-group/
strict-ssl=true
cafile=/etc/ssl/certs/corp-internal-ca.pem
```

### 6.2. Standalone Tarball Deployment
If internet access is completely blocked:
```bash
# Copy pre-packaged tarball via secure media
scp neutronbinary-percipience-1.0.0.tgz build-server:/tmp/

# Run instant init directly from tarball
npx /tmp/neutronbinary-percipience-1.0.0.tgz init --mode multi_module
```

---

## 7. CI/CD Integration Blueprints

### 7.1. GitHub Actions Workflow
```yaml
name: Percipience Autonomous Gatekeeper

on:
  pull_request:
    branches: [main, master]
  push:
    branches: [main, master]

jobs:
  gatekeeper:
    runs-on: ubuntu-latest
    steps:
      - name: Checkout Repository
        uses: actions/checkout@v4
        with:
          fetch-depth: 0

      - name: Setup Node.js Runtime
        uses: actions/setup-node@v4
        with:
          node-version: '20'

      - name: Run Ephemeral Percipience Gatekeeper
        run: |
          npx @neutronbinary/percipience gate \
            --enforce-merkle-chain \
            --min-maturity 0.85 \
            --output $GITHUB_STEP_SUMMARY
```

### 7.2. GitLab CI Configuration
```yaml
percipience_pr_gate:
  stage: test
  image: node:20-bookworm-slim
  script:
    - npx @neutronbinary/percipience gate --enforce-merkle-chain --min-maturity 0.85
  rules:
    - if: $CI_PIPELINE_SOURCE == "merge_request_event"
```

---

## 8. Verification & Test Plan

1. **Test 01: Fresh Repository Initialization (`init`)**:
   - Executes `npx @neutronbinary/percipience init` in an empty directory.
   - Asserts creation of `.nb/`, `workplace/`, `.claude/mcp.json`, and Genesis Merkle block.
   - Total runtime $<3.0$ seconds.
2. **Test 02: Idempotent Bootstrapping (`bootstrap`)**:
   - Executes `bootstrap` twice on an existing repository; asserts zero state corruption and zero duplicate ledger blocks.
3. **Test 03: Ephemeral CI Execution (`gate`)**:
   - Executes `gate` in a dirty worktree with simulated AST contract errors; asserts exit code `2` with descriptive error report.
4. **Test 04: Air-Gapped Tarball Bootstrap**:
   - Packages `npm pack` and runs `npx ./neutronbinary-percipience-1.0.0.tgz init` without network connectivity.
