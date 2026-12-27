-- sdkwork:migration-down
-- id: 0024_chat_payload_size_bounds
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Remove the chat payload byte-bound constraints added by 0024.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent_session_item
    DROP CONSTRAINT IF EXISTS ck_ai_agent_session_item_content_size;

ALTER TABLE ai_agent_session_item
    DROP CONSTRAINT IF EXISTS ck_ai_agent_session_item_provider_payload_size;

ALTER TABLE ai_agent_turn
    DROP CONSTRAINT IF EXISTS ck_ai_agent_turn_streaming_content_size;

ALTER TABLE ai_agent_runtime_execution
    DROP CONSTRAINT IF EXISTS ck_ai_agent_runtime_execution_input_payload_size;

ALTER TABLE ai_agent_runtime_execution
    DROP CONSTRAINT IF EXISTS ck_ai_agent_runtime_execution_output_payload_size;

COMMIT;
