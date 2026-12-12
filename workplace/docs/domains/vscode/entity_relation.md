<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">VSCode Domain</span>
</div>

# Visual Studio Code Extension Entity-Relationship Models

```mermaid
erDiagram
  EXTENSION_HOST ||--|| LSP_CLIENT : manages
  LSP_CLIENT ||--|| LSP_SERVER : communicates
  EXTENSION_HOST ||--o{ TREE_VIEW_ITEM : populates
  EXTENSION_HOST ||--|| WEBVIEW_PANEL : hosts
  WEBVIEW_PANEL ||--o{ MERKLE_BLOCK_VIEW : renders
```
