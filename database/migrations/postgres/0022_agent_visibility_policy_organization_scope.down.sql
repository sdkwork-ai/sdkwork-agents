-- sdkwork:migration
-- id: 0022_agent_visibility_policy_organization_scope (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

DELETE FROM agent_visibility_policy
WHERE organization_id <> 0;

ALTER TABLE agent_visibility_policy
    DROP CONSTRAINT IF EXISTS agent_visibility_policy_pkey;

ALTER TABLE agent_visibility_policy
    ADD CONSTRAINT agent_visibility_policy_pkey
    PRIMARY KEY (tenant_id);

ALTER TABLE agent_visibility_policy
    DROP COLUMN IF EXISTS organization_id;

COMMIT;
