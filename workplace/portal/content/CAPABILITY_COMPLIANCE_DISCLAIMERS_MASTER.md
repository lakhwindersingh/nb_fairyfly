# Percipience Capability Compliance, Disclaimers & Telemetry Undertakings Master Compendium

**Plan ID**: `ext_capability_compliance_documentation` (`1.0.0`)  
**Scope**: Neutron Binary Percipience Context Engineering OS — Local Workspace Node `(a)`, Enterprise Control Center `(b)`, SaaS Onboarding Portal `(c)`, and IDE Plugins.

---

## 1. Purpose & Legal Boundary

Percipience provides deterministic context engineering, AST skeletonization, Merkle DAG auditability, multi-model swarm orchestration, and license-governed fleet telemetry. To protect developers, tenant administrators, and Neutron Binary, every subsystem is governed by explicit operational instructions, zero-source-egress privacy undertakings, and UCC § 2-316 software "AS IS" warranty disclaimers.

---

## 2. Subsystem Compliance & Disclaimer Catalog

### 2.1 AST Pruning & Token FinOps (`CAP-03`)
- **Audience**: Developer, FinOps Lead
- **Instructions**: Run `percipience tokens` or inspect `.nb/context/ledger/token_savings_ledger.yaml` to review token reduction and gross/net savings.
- **Privacy Undertaking**: AST skeletonization runs locally inside the workspace; no source code or symbol bodies are transmitted to Control Center `(b)` or SaaS `(c)`.
- **Disclaimer**: Token counts and USD savings are deterministic estimates derived from tokenizer heuristics and reference model pricing, not binding cloud billing invoices.

### 2.2 Merkle DAG Ledger & Sealing
- **Audience**: SRE, Compliance Auditor
- **Instructions**: Run `percipience audit` to verify SHA-256 chain integrity across `.nb/context/ledger/context_ledger.yaml`.
- **Privacy Undertaking**: Ledger blocks store SHA-256 digests, timestamps, and action metadata only.
- **Disclaimer**: Merkle sealing provides cryptographic tamper-evidence for context state transitions; it does not replace Git remote backups or immutable cloud storage.

### 2.3 Rulesync Policy Projection (`CAP-37`)
- **Audience**: Developer, Platform Admin
- **Instructions**: Edit canonical rules under `.rulesync/rules/` and run `percipience rulesync generate` followed by `percipience rulesync check`.
- **Privacy Undertaking**: Projection operates strictly on local repository files across 15 supported AI tool targets.
- **Disclaimer**: Generated rule files are build artifacts; operators remain responsible for reviewing policy changes before committing.

### 2.4 Swarm Execution & Multi-Model Consensus
- **Audience**: Developer, SRE
- **Instructions**: Use `percipience swarm` with worktree isolation and always run `percipience gate` before merging.
- **Privacy Undertaking**: Model prompts and responses follow configured provider endpoints; Percipience does not store prompt payloads in fleet telemetry.
- **Disclaimer**: Autonomous agent code generation is probabilistic. Human engineering review and deterministic CI gates are mandatory before production deployment.

### 2.5 MicroVM Sandbox Execution
- **Audience**: SRE, Security Engineer
- **Instructions**: Execute untrusted or generated workloads via `percipience bootstrap` and containerized DEWS runner images.
- **Privacy Undertaking**: Ephemeral sandboxes discard transient runtime state after execution.
- **Disclaimer**: Kernel/process isolation reduces blast radius but provides no absolute warranty against host kernel or hardware zero-day vulnerabilities.

### 2.6 OIDC & CBAC Workload Tokens
- **Audience**: Security Engineer, Tenant Admin
- **Instructions**: Mint short-lived JWT/CBAC workload tokens via `POST /api/auth/token` (`PERCIPIENCE_JWT_SECRET`) and validate PII redaction via `POST /api/security/pii-mask`.
- **Privacy Undertaking**: Private signing keys remain in operator-controlled enclaves or KMS.
- **Disclaimer**: Tenant administrators are solely responsible for IAM role scoping, audience validation, and key rotation schedules.

### 2.7 Ed25519 `.nblic` Licensing & Seat Quotas
- **Audience**: Tenant Admin
- **Instructions**: Mint `.nblic` licenses via SaaS `(c)` (`/api/saas/licenses/mint`), import into Control Center `(b)` if self-hosted, and load into nodes via `--license-file` or `/api/workspace/license/upload`.
- **Privacy Undertaking**: Asymmetric Ed25519 verification requires only the SaaS public key on local nodes and self-hosted Control Centers.
- **Disclaimer**: Expired or revoked licenses automatically downgrade IDE and node entitlements to `plan_free`. Seat quotas are enforced per `tenant_id`.

### 2.8 Fleet Heartbeats & Enterprise Control Center `(b)`
- **Audience**: Tenant Admin, SRE
- **Instructions**: Start nodes with `percipience server --mode local --license-file ... --heartbeat-interval-secs 30`; view fleet status on `/control-center` and compliance telemetry on `/api/fleet/compliance`.
- **Privacy Undertaking**: **Zero-Source-Egress Guarantee** — heartbeats transmit only `node_id`, `hostname`, `tenant_id`, `license_id`, `active_worktrees`, `total_tokens_saved`, `total_gross_savings_usd`, and `merkle_commits`.
- **Disclaimer**: Control Center ingests latest-snapshot telemetry without per-health-check aggregation. Telemetry availability depends on network reachability to the configured `control_center_url`.

### 2.9 SaaS Onboarding & Monthly/Yearly Subscriptions `(c)`
- **Audience**: Tenant Admin, Evaluator
- **Instructions**: Create tenant accounts on `/onboarding` (`POST /api/saas/accounts`), select `monthly` (30-day cycle) or `yearly` (365-day cycle with 20% annual discount), manage/switch tiers via `POST /api/saas/subscriptions`, and mint `.nblic` licenses.
- **Privacy Undertaking**: SaaS stores only organization name, admin email, tier, billing cycle, compliance acceptance timestamp, and minted license metadata.
- **Disclaimer**: Provided "AS IS" under UCC § 2-316 without implied warranties; subscription cancellations take effect at the end of the active 30-day or 365-day license period.

### 2.10 IntelliJ / PyCharm & VS Code IDE Plugins `(a)`
- **Audience**: Developer
- **Instructions**: Install the IDE plugin in a workspace containing `.nb/keys/*.nblic` or `tenant_license.json`; actions adjust automatically by tier.
- **Privacy Undertaking**: IDE plugin bundles include only the `(a)` local variant and exclude `(b)` Control Center and `(c)` SaaS surfaces.
- **Disclaimer**: Feature gating reflects local license state; verify license expiry when working offline.

### 2.11 7-Stage Pre-Merge Gatekeeper
- **Audience**: Developer, CI/CD Operator
- **Instructions**: Run `percipience gate` prior to PR merge to validate AST syntax, wire contracts, unit tests, security, docs sync, and parity score.
- **Privacy Undertaking**: Gatekeeper runs hermetically inside the local or CI workspace.
- **Disclaimer**: Passing automated gates does not substitute for human security and architectural sign-off.

### 2.12 Cloud-Agnostic Substrate & Multi-Tenant Persistence
- **Audience**: SRE, Infrastructure Operator
- **Instructions**: Configure `PERCIPIENCE_DATABASE_URL` (MySQL/Cloud SQL or PostgreSQL) or `PERCIPIENCE_DATA_DIR` for Control Center persistence and `PERCIPIENCE_JWT_SECRET` for authenticated fleet access.
- **Privacy Undertaking**: Fleet queries and persistence records are strictly scoped by `tenant_id`.
- **Disclaimer**: Database backups, TLS termination, and disaster recovery SLAs are the responsibility of the hosting operator.
