-- =============================================================================
-- Percipience Control Center — Multi-Tenant PostgreSQL / Cloud SQL RLS Schema
-- =============================================================================

CREATE TABLE IF NOT EXISTS percipience_tenant_snapshots (
    tenant_id     TEXT PRIMARY KEY,
    snapshot_json TEXT NOT NULL,
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

ALTER TABLE percipience_tenant_snapshots ENABLE ROW LEVEL SECURITY;

DROP POLICY IF EXISTS tenant_isolation_policy ON percipience_tenant_snapshots;
CREATE POLICY tenant_isolation_policy ON percipience_tenant_snapshots
    USING (
        current_setting('app.current_tenant_id', true) = '*'
        OR tenant_id = current_setting('app.current_tenant_id', true)
    )
    WITH CHECK (
        current_setting('app.current_tenant_id', true) = '*'
        OR tenant_id = current_setting('app.current_tenant_id', true)
    );
