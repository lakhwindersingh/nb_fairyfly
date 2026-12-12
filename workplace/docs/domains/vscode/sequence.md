<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Domain</span>
</div>

# Visual Studio Code Extension Runtime Execution & Sequence Flows

```mermaid
sequenceDiagram
  autonumber
  participant Editor as VSCode Editor
  participant LSPClient as LSP Client (extension.ts)
  participant LSPServer as LSP 3.17 Server
  participant Webview as Webview Dashboard Panel

  Editor->>LSPClient: Document Open / Edit (.yaml contract)
  LSPClient->>LSPServer: textDocument/didChange
  LSPServer->>LSPServer: Validate against schema & AST invariants
  LSPServer-->>LSPClient: textDocument/publishDiagnostics
  LSPClient-->>Editor: Display inline gutters & squiggly errors
  Editor->>LSPClient: CodeLens Execute "Run Autonomous Gate"
  LSPClient->>Webview: PostMessage refresh DAG view
  Webview-->>Editor: Render updated Merkle State
```
