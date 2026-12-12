<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">SaaS Portal Domain</span>
</div>

# Enterprise SaaS Portal Entity-Relationship Models

```mermaid
erDiagram
  TENANT_ORGANIZATION ||--o{ TENANT_USER : employs
  TENANT_ORGANIZATION ||--o{ SUBSCRIPTION_INVOICE : billed
  SUBSCRIPTION_INVOICE ||--o{ TOKEN_SAVINGS_LINE_ITEM : itemizes
  TENANT_ORGANIZATION ||--o{ RECOVERY_POINT_CHECKPOINT : owns
  TENANT_USER ||--o{ RBAC_ROLE_ASSIGNMENT : granted
```
