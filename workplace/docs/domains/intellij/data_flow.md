<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IntelliJ / PyCharm Domain</span>
</div>

# IntelliJ IDEA & PyCharm Plugin Data Flow & Pipeline Streams

```mermaid
flowchart LR
  Source["Raw Source Code<br/>(PyFile / PsiClass)"]
  Visitor["PsiAstVisitor<br/>(Class & Function Skeletons)"]
  Pruner["AST Pruner Engine<br/>(Strip implementation bodies)"]
  Broker["Sandbox Broker<br/>(Enforce sandbox_permission_contract)"]
  LLM["Third-Party AI Assistants<br/>(Copilot, Continue, Cody)"]
  Ledger["Token Savings Ledger<br/>(token_savings_ledger.yaml)"]

  Source --> Visitor --> Pruner --> Broker --> LLM
  Pruner --> Ledger
```
