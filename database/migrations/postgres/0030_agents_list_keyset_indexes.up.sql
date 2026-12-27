-- sdkwork:migration
-- id: 0030_agents_list_keyset_indexes
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Add keyset/list indexes for scheduled-task lists, tool asset
--   lists, execution-host lists, and tool-configuration lists whose default
--   or filtered orderings were not served by an existing index.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while building indexes; light table reads
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE INDEX IF NOT EXISTS idx_ai_agent_task_tenant_created
    ON ai_agent_task (
        tenant_id, organization_id, created_at DESC, id DESC
    );

CREATE INDEX IF NOT EXISTS idx_ai_agent_task_tenant_agent_created
    ON ai_agent_task (
        tenant_id, organization_id, agent_id, created_at DESC, id DESC
    );

CREATE INDEX IF NOT EXISTS idx_ai_agent_task_tenant_owner_created
    ON ai_agent_task (
        tenant_id, organization_id, owner_user_id, created_at DESC, id DESC
    );

DROP INDEX IF EXISTS idx_ai_agent_tool_asset_tenant_user;

CREATE INDEX IF NOT EXISTS idx_ai_agent_tool_asset_scope_created
    ON ai_agent_tool_asset (
        tenant_id, organization_id, created_at DESC, id DESC
    )
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_ai_agent_tool_asset_user_created
    ON ai_agent_tool_asset (
        tenant_id, organization_id, user_id, created_at DESC, id DESC
    )
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_ai_agent_execution_host_scope_created
    ON ai_agent_execution_host (
        tenant_id, organization_id, created_at DESC, id DESC
    )
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_ai_agent_tool_configuration_scope_updated
    ON ai_agent_tool_configuration (
        tenant_id, organization_id, updated_at DESC, id DESC
    )
    WHERE deleted_at IS NULL;

COMMIT;
