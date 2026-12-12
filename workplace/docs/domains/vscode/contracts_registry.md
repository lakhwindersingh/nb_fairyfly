<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Domain</span>
</div>

# Visual Studio Code Extension Contracts Registry

## Machine-Readable Contracts
| Contract File | Schema Standard | Description |
| :--- | :--- | :--- |
| `.nb/context/contracts/package_json_manifest_contract.json` | JSON Schema Draft-07 | Extension manifest schema, activation events & configuration |
| `.nb/context/contracts/lsp_protocol_contract.yaml` | YAML Spec (LSP 3.17) | Methods, notifications, diagnostics, and CodeLens interfaces |
| `.nb/context/contracts/webview_message_rpc_contract.json` | JSON-RPC 2.0 | PostMessage schema between Webview panel and Extension Host |
