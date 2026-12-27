-- sdkwork:migration-down
-- id: 0028_chat_list_keyset_indexes
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the chat list keyset indexes added by 0028.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_agent_timeline;
DROP INDEX IF EXISTS idx_ai_agent_interaction_session_created;
DROP INDEX IF EXISTS idx_ai_agent_turn_session_status_timeline;
DROP INDEX IF EXISTS idx_ai_agent_session_tenant_created;

COMMIT;
