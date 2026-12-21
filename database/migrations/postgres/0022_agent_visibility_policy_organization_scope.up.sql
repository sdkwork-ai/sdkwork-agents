-- sdkwork:migration
-- id: 0022_agent_visibility_policy_organization_scope
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Bind the Agent/expert catalog role-restriction policy to the
--   verified login lane. TENANT sessions use organization_id = 0; ORGANIZATION
--   sessions use the positive organization id from their access token. Existing
--   rows migrate to the tenant-global lane, never widening a positive
--   organization.
-- reversible: true
-- rollback: down-migration (removes organization-specific policy rows)
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE agent_visibility_policy
    ADD COLUMN IF NOT EXISTS organization_id BIGINT NOT NULL DEFAULT 0;

ALTER TABLE agent_visibility_policy
    DROP CONSTRAINT IF EXISTS agent_visibility_policy_pkey;

ALTER TABLE agent_visibility_policy
    ADD CONSTRAINT agent_visibility_policy_pkey
    PRIMARY KEY (tenant_id, organization_id);

COMMIT;
