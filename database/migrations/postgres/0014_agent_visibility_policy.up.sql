-- sdkwork:migration
-- id: 0014_agent_visibility_policy
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Add the per-tenant "role restriction" switch for the Agent catalog.
--   Off means every viewer sees the same published catalog; on means an agent
--   with a non-empty allowed_role_codes list is visible only to a viewer
--   holding one of them. The role list itself stays on ai_agent for now; this
--   migration only adds the switch so the behavior matches the other catalogs.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS agent_visibility_policy (
    tenant_id                BIGINT NOT NULL PRIMARY KEY,
    role_restriction_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    version                  BIGINT NOT NULL DEFAULT 1,
    updated_at               TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_by               BIGINT NOT NULL DEFAULT 0,
    CONSTRAINT ck_agent_visibility_policy_version CHECK (version > 0)
);

COMMIT;
