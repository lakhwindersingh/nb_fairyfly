<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IntelliJ / PyCharm Plugin Domain</span>
</div>

# IntelliJ IDEA & PyCharm Plugin Domain

> **Canonical Target**: `workplace/modules/mod_intellij_plugin/`  
> **Wire Contracts**: `.nb/context/contracts/intellij_plugin_manifest_contract.json`, `sandbox_permission_contract.json`, `psi_ast_bridge_contract.yaml`

This domain covers the native Kotlin plugin delivered to IntelliJ IDEA and PyCharm. It provides the Percipience ToolWindow, real-time PSI AST compression, the SandboxPermissionBroker for third-party AI plugin governance, and zero-click workspace bootstrapping.

## Documents in this domain

| File | Description |
| :--- | :--- |
| [architecture.md](architecture.md) | C4 topology, component diagram, and ToolWindow tab layout |
| [data_flow.md](data_flow.md) | PSI visitor pipeline, token pruning flow, and status bar update stream |
| [sequence.md](sequence.md) | Runtime sequence: IDE startup → PSI traversal → Merkle seal |
| [entity_relation.md](entity_relation.md) | ER schema for IDE projects, PSI files, AST symbols, and ledger blocks |
| [contracts_registry.md](contracts_registry.md) | All wire contracts bound to this domain |
