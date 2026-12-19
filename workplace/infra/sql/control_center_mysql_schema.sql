-- =============================================================================
-- Percipience Control Center — Multi-Tenant MySQL / Cloud SQL Schema
-- Database: nb_percipience (Instance: nb-market-replica)
-- =============================================================================

CREATE TABLE IF NOT EXISTS percipience_tenant_snapshots (
    tenant_id     VARCHAR(128) NOT NULL PRIMARY KEY,
    snapshot_json LONGTEXT NOT NULL,
    updated_at    TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP ON UPDATE CURRENT_TIMESTAMP
) ENGINE=InnoDB DEFAULT CHARSET=utf8mb4 COLLATE=utf8mb4_unicode_ci;
