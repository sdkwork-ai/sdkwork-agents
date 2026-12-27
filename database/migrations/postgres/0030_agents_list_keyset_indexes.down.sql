-- sdkwork:migration-down
-- id: 0030_agents_list_keyset_indexes
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the list keyset indexes added by 0030 and restore the prior
--   tool-asset user index shape.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP INDEX IF EXISTS idx_ai_agent_tool_configuration_scope_updated;
DROP INDEX IF EXISTS idx_ai_agent_execution_host_scope_created;
DROP INDEX IF EXISTS idx_ai_agent_tool_asset_user_created;
DROP INDEX IF EXISTS idx_ai_agent_tool_asset_scope_created;

CREATE INDEX IF NOT EXISTS idx_ai_agent_tool_asset_tenant_user
    ON ai_agent_tool_asset (tenant_id, organization_id, user_id, created_at DESC);

DROP INDEX IF EXISTS idx_ai_agent_task_tenant_created;
DROP INDEX IF EXISTS idx_ai_agent_task_tenant_agent_created;
DROP INDEX IF EXISTS idx_ai_agent_task_tenant_owner_created;

COMMIT;
