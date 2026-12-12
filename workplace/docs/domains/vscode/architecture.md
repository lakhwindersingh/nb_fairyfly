<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Domain</span>
</div>

# Visual Studio Code Extension Space Architecture

> **Autonomously Maintained by**: `agent_vscode_extension_architect`  
> **Status**: ✅ Verified Valid Mermaid  
> **Canonical Target**: `workplace/modules/mod_vscode_extension/`

## 1. System Topology & Component Layout

```mermaid
graph TD
  subgraph VSCode_Host["VSCode Extension Host"]
    Ext["Extension Entrypoint<br/>(src/extension.ts)"]
    LSP["Language Server Client<br/>(vscode-languageclient/node)"]
    TreeViews["TreeDataProvider Views<br/>(Workflows, Agents, Merkle)"]
    StatusBar["StatusBar Item<br/>(Live Token Savings & Merkle Seal)"]
    Webview["Webview Panel<br/>(percipience.dashboard)"]
  end

  subgraph LanguageServer["LSP 3.17 Server Process"]
    LSPServer["LanguageServer Daemon<br/>(CodeLens, Diagnostics, Hovers)"]
    SchemaVal["Contract Schema Validator<br/>(JSON/YAML AST Validator)"]
  end

  subgraph Local_Daemon["Local Percipience Control Plane"]
    Daemon["JSON-RPC Socket Client<br/>(daemonClient.ts)"]
    Merkle["Merkle State Chain<br/>(context_ledger.yaml)"]
  end

  Ext --> LSP
  Ext --> TreeViews
  Ext --> StatusBar
  Ext --> Webview
  LSP --> LSPServer
  LSPServer --> SchemaVal
  Ext --> Daemon
  Daemon --> Merkle
```
