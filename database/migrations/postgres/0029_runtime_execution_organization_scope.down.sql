-- sdkwork:migration-down
-- id: 0029_runtime_execution_organization_scope
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Restore the pre-0029 tenant+agent runtime execution uniqueness and
--   list indexes. Fails closed if organization-scoped duplicates were created.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_agent_timeline;
DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_list;

CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_list
    ON ai_agent_runtime_execution (tenant_id, agent_id, status, requested_at DESC, execution_id DESC);

CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_agent_timeline
    ON ai_agent_runtime_execution (tenant_id, agent_id, requested_at DESC, execution_id DESC);

ALTER TABLE ai_agent_runtime_execution
    DROP CONSTRAINT IF EXISTS uk_ai_agent_runtime_execution;

ALTER TABLE ai_agent_runtime_execution
    ADD CONSTRAINT uk_ai_agent_runtime_execution
    UNIQUE (tenant_id, agent_id, execution_id);

COMMIT;
