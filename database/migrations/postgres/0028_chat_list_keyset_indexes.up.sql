-- sdkwork:migration
-- id: 0028_chat_list_keyset_indexes
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Add bounded keyset/list indexes for the session, turn, interaction,
--   and runtime-execution list paths where optional filters prevented the
--   existing status-leading indexes from serving the default unfiltered order.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while build indexes; light table reads
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE INDEX IF NOT EXISTS idx_ai_agent_session_tenant_created
    ON ai_agent_session (tenant_id, organization_id, created_at DESC, id DESC)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_ai_agent_turn_session_status_timeline
    ON ai_agent_turn (
        tenant_id, organization_id, session_id, status, created_at DESC, id DESC
    );

CREATE INDEX IF NOT EXISTS idx_ai_agent_interaction_session_created
    ON ai_agent_interaction (
        tenant_id, organization_id, session_id, created_at DESC, id DESC
    );

CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_agent_timeline
    ON ai_agent_runtime_execution (
        tenant_id, agent_id, requested_at DESC, execution_id DESC
    );

COMMIT;
