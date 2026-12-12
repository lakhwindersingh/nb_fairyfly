<div style="background:#0A1628;color:#fff;padding:12px 24px;border-radius:6px;margin-bottom:20px;display:flex;align-items:center;gap:16px;">
  <strong style="font-size:1.1em;letter-spacing:0.04em;">NEUTRON BINARY LLC</strong>
  <span style="opacity:0.5;margin:0 4px;">|</span>
  <span style="opacity:0.85;">Percipience Context Engineering OS</span>
  <span style="margin-left:auto;font-size:0.8em;opacity:0.6;">Enterprise SaaS Portal Domain</span>
</div>

# Enterprise SaaS Portal Domain

> **Canonical Target**: `workplace/modules/mod_portal_marketing/` & `workplace/portal/server.py`  
> **Wire Contracts**: `.nb/context/contracts/portal_openapi_spec.yaml`, `billing_meter_contract.yaml`, `onboarding_contract.yaml`, `observability_contract.yaml`

This domain covers the multi-tenant SaaS cloud portal running at `http://localhost:3000`. It delivers 15 interactive tabs including the Plan Tier Matrix, SDLC Capabilities Catalog, FinOps ROI Calculator, Swarm Governance Dashboard, and the authenticated Client Space with SEC 17a-4 / FINRA WORM audit access.

## Documents in this domain

| File | Description |
| :--- | :--- |
| [architecture.md](architecture.md) | Portal server topology, gateway enclave, and tenant isolation boundaries |
| [data_flow.md](data_flow.md) | Stripe webhook ingestion, billing event pipeline, and observability telemetry stream |
| [sequence.md](sequence.md) | Tenant onboarding → BYOR VCS binding → license provisioning sequence |
| [entity_relation.md](entity_relation.md) | ER schema for tenants, subscriptions, billing events, and WORM audit records |
| [contracts_registry.md](contracts_registry.md) | All wire contracts bound to this domain |
