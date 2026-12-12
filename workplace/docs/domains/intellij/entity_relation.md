<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">IntelliJ / PyCharm Domain</span>
</div>

# IntelliJ IDEA & PyCharm Plugin Entity-Relationship Models

```mermaid
erDiagram
  IDE_PROJECT ||--o{ PSI_FILE : contains
  PSI_FILE ||--o{ AST_SYMBOL : defines
  AST_SYMBOL ||--|| TOKEN_SAVINGS_RECORD : computes
  IDE_PROJECT ||--|| SANDBOX_BROKER : enforces
  SANDBOX_BROKER ||--o{ PERMISSION_RULE : evaluates
  IDE_PROJECT ||--|| MERKLE_CHAIN_STATE : tracks
```
