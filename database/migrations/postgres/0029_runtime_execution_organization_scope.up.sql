-- sdkwork:migration
-- id: 0029_runtime_execution_organization_scope
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Bind ai_agent_runtime_execution identity and list keyset indexes to
--   the resolved organization scope so execution records, retrieval, update,
--   and pagination never cross organization lanes inside one tenant.
-- reversible: true
-- rollback: down-migration (requires no duplicate execution_id per tenant/agent
--   across organizations, the pre-0029 uniqueness invariant)
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while rebuilding indexes and constraint
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent_runtime_execution
    DROP CONSTRAINT IF EXISTS uk_ai_agent_runtime_execution;

ALTER TABLE ai_agent_runtime_execution
    ADD CONSTRAINT uk_ai_agent_runtime_execution
    UNIQUE (tenant_id, organization_id, agent_id, execution_id);

DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_list;
DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_agent_timeline;

CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_list
    ON ai_agent_runtime_execution (
        tenant_id, organization_id, agent_id, status, requested_at DESC, execution_id DESC
    );

CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_agent_timeline
    ON ai_agent_runtime_execution (
        tenant_id, organization_id, agent_id, requested_at DESC, execution_id DESC
    );

COMMIT;
