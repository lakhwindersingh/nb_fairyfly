<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Data Flows</span>
</div>

# Data Transformation Pipelines & Event Streams

> **Autonomously Synchronized**: 2026-12-11T00:00:00+00:00  
> **Engine**: `agent_living_doc_architect` (CAP-21)  
> **Diagram Validation**: Pipeline: ✅ Valid | State: ✅ Valid

## End-to-End Ingestion & Execution Pipeline
```mermaid
flowchart TD
  MVS["MVS Input Specs<br/>(user/inputs/templates/)"] --> Derivation["ASG Derivation Engine<br/>(Normalize into Canonical Graph)"]
  Derivation --> ASTPruner["Tree-Sitter AST Pruner<br/>(70-85% Target Token Reduction — 6D Standard)"]
  ASTPruner --> TierRouter{"Cognitive Router<br/>(.nb/config/token_compression_rules.yaml)"}
  
  TierRouter -->|"High Reasoning (Architecture / Security)"| TierA["Tier A (Frontier)<br/>Claude-3-7-Sonnet / Gemini-2.0-Pro"]
  TierRouter -->|"Fast / High Throughput (Diffs / Scaffolding)"| TierB["Tier B (Compact)<br/>Claude-3-5-Haiku / Gemini-2.0-Flash"]

  TierA --> DAGOrchestrator["Dynamic DAG Orchestrator<br/>(Kahn Acyclicity, D≤3, N≤20)"]
  TierB --> DAGOrchestrator

  DAGOrchestrator --> Worktree["Ephemeral Sandboxed Worktree<br/>(.nb/workspaces/wt_uuid/ + CBAC Token)"]
  Worktree --> SelfReflect["Self-Reflection Engine<br/>(5-Pillar Critic, Score ≥ 0.85, Max 3 Passes)"]
  SelfReflect --> Gatekeeper["PR Verification Gatekeeper<br/>(7-Stage Security, Contract, & Flaky Checks)"]
  Gatekeeper --> LivingDoc["Living Doc Engine<br/>(Mermaid Synthesis into workplace/docs/)"]
  LivingDoc --> MerkleSeal["Merkle Hash Chain & Atomic Replace<br/>(.nb/context/ledger/context_ledger.yaml)"]
  MerkleSeal --> EpochArchive["Rolling Epoch Checkpointer<br/>(.nb/context/ledger/archive/epoch_*.json)"]
  MerkleSeal --> WORMVault["SEC 17a-4 / FINRA WORM Vault<br/>(.nb/workspaces/worm_vault/block_*.json)"]
```

## Artifact State Lifecycle
```mermaid
stateDiagram-v2
  [*] --> Scaffolded: MVS Specification Derived
  Scaffolded --> InDevelopment: Worktree Lease Acquired
  InDevelopment --> Testing: Bounded TDD Execution
  Testing --> InDevelopment: Test Failure (Retry < 3)
  Testing --> Quarantined: Non-deterministic Flakiness Detected
  Quarantined --> Testing: Mock Injected / Stabilized
  Testing --> Verified: All Unit & Integration Tests Pass
  Verified --> LivingDocSynced: Living Documentation & Mermaid Visuals Compiled
  LivingDocSynced --> MerkleSealed: Atomic Merkle Block Append
  MerkleSealed --> [*]: PR Merged to Main
```
