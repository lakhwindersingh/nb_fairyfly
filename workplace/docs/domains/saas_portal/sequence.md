<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">SaaS Portal Domain</span>
</div>

# Enterprise SaaS Portal Runtime Execution & Sequence Flows

```mermaid
sequenceDiagram
  autonumber
  participant Tenant as Tenant Admin / Client App
  participant Gateway as Portal API Gateway (server.py)
  participant Auth as RBAC & Session Store
  participant Ledger as Merkle Ledger Engine

  Tenant->>Gateway: POST /api/auth/login (client_id, api_key)
  Gateway->>Auth: Validate Credentials & Generate Token
  Auth-->>Gateway: Session Token Issued
  Gateway-->>Tenant: Return Authenticated Session
  Tenant->>Gateway: GET /api/client/finops-invoices (Bearer Token)
  Gateway->>Auth: Authorize Scope (AUDITOR / ADMIN)
  Gateway->>Ledger: Query Itemized Token Savings
  Ledger-->>Gateway: Return Gross Savings & 15% Fees
  Gateway-->>Tenant: Stream JSON Invoices
```
