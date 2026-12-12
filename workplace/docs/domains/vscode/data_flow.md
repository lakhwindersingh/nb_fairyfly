<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Domain</span>
</div>

# Visual Studio Code Extension Data Flow & Event Streams

```mermaid
flowchart LR
  YAMLDoc["YAML Contract / Plan"]
  LSP["LSP Diagnostic Server"]
  Diagnostics["VSCode Diagnostic Collection"]
  TreeProvider["Workflow / Agent TreeView"]
  Webview["Webview UI Toolkit DAG"]
  Ledger["Merkle State Ledger"]

  YAMLDoc --> LSP --> Diagnostics
  Ledger --> TreeProvider
  Ledger --> Webview
```
