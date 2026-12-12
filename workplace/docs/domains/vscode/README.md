<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Extension Domain</span>
</div>

# Visual Studio Code Extension Domain

> **Canonical Target**: `workplace/modules/mod_vscode_extension/`  
> **Wire Contracts**: `.nb/context/contracts/package_json_manifest_contract.json`, `lsp_protocol_contract.yaml`, `sandbox_permission_contract.json`

This domain covers the TypeScript VSCode extension. It provides the status bar token savings meter, a virtual Language Server Protocol host, webview RPC dashboard, agent tree and workflow tree providers, and code lens diagnostics for contract violations.

## Documents in this domain

| File | Description |
| :--- | :--- |
| [architecture.md](architecture.md) | Extension host, LSP topology, and webview panel layout |
| [data_flow.md](data_flow.md) | YAML contract ingestion, LSP diagnostic event stream, and status bar update flow |
| [sequence.md](sequence.md) | Activation → daemon connect → LSP diagnostics → Merkle seal sequence |
| [entity_relation.md](entity_relation.md) | ER schema for extension host, LSP client/server, and document models |
| [contracts_registry.md](contracts_registry.md) | All wire contracts bound to this domain |
