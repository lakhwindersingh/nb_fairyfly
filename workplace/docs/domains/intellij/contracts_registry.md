<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IntelliJ / PyCharm Domain</span>
</div>

# IntelliJ IDEA & PyCharm Plugin Contracts Registry

## Machine-Readable Contracts
| Contract File | Schema Standard | Description |
| :--- | :--- | :--- |
| `.nb/context/contracts/intellij_plugin_manifest_contract.json` | JSON Schema Draft-07 | Plugin XML and Gradle configuration metadata |
| `.nb/context/contracts/psi_ast_bridge_contract.yaml` | YAML Spec | In-memory PSI extraction and AST skeletonization interface |
| `.nb/context/contracts/daemon_rpc_contract.json` | JSON-RPC 2.0 | IPC protocol between IntelliJ plugin and CLI daemon |
| `.nb/context/contracts/sandbox_permission_contract.json` | JSON Schema Draft-07 | Multi-tier sandbox source permissions for third-party LLMs |
