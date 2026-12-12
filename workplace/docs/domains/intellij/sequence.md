<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IntelliJ / PyCharm Domain</span>
</div>

# IntelliJ IDEA & PyCharm Plugin Runtime Execution & Sequence Flows

```mermaid
sequenceDiagram
  autonumber
  participant Dev as Developer / IDE Editor
  participant Action as InspectAstAction (Shift+Alt+P)
  participant PSI as PsiAstBridge
  participant Broker as SandboxPermissionBroker
  participant Popup as ToolWindow Popup / Dialog

  Dev->>Action: Trigger Keybinding / Action
  Action->>PSI: Request In-Memory PSI Traversal(currentFile)
  PSI->>PSI: Strip function bodies & retain signatures (<35ms)
  PSI->>Broker: Filter through Sandbox Invariants (READ_PRUNED)
  Broker-->>Action: Return Formatted AST Skeleton + Token Diff
  Action->>Popup: Render AST Preview & 65% Token Compression Stats
  Popup-->>Dev: Display Verified Skeleton
```
