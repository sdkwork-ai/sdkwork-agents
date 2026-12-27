-- sdkwork:migration
-- id: 0024_chat_payload_size_bounds
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Enforce the application payload byte bounds on the hot Session
--   transcript and execution rows so oversized chat content, provider payloads,
--   runtime execution payloads, and streaming checkpoints fail closed at the
--   database boundary. Constraints are added NOT VALID first and then validated
--   online so existing development schemas converge without a long
--   ACCESS EXCLUSIVE scan.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: brief ACCESS EXCLUSIVE to attach constraints, SHARE UPDATE EXCLUSIVE to validate
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DO $sdkwork_agents_chat_payload_bounds$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_session_item_content_size'
          AND conrelid = 'ai_agent_session_item'::regclass
    ) THEN
        ALTER TABLE ai_agent_session_item
            ADD CONSTRAINT ck_ai_agent_session_item_content_size
            CHECK (content IS NULL OR octet_length(content) <= 262144) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_session_item_provider_payload_size'
          AND conrelid = 'ai_agent_session_item'::regclass
    ) THEN
        ALTER TABLE ai_agent_session_item
            ADD CONSTRAINT ck_ai_agent_session_item_provider_payload_size
            CHECK (provider_payload_json IS NULL OR octet_length(provider_payload_json::text) <= 1048576) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_turn_streaming_content_size'
          AND conrelid = 'ai_agent_turn'::regclass
    ) THEN
        ALTER TABLE ai_agent_turn
            ADD CONSTRAINT ck_ai_agent_turn_streaming_content_size
            CHECK (streaming_content IS NULL OR octet_length(streaming_content) <= 4194304) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_runtime_execution_input_payload_size'
          AND conrelid = 'ai_agent_runtime_execution'::regclass
    ) THEN
        ALTER TABLE ai_agent_runtime_execution
            ADD CONSTRAINT ck_ai_agent_runtime_execution_input_payload_size
            CHECK (octet_length(input_payload_json::text) <= 1048576) NOT VALID;
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_runtime_execution_output_payload_size'
          AND conrelid = 'ai_agent_runtime_execution'::regclass
    ) THEN
        ALTER TABLE ai_agent_runtime_execution
            ADD CONSTRAINT ck_ai_agent_runtime_execution_output_payload_size
            CHECK (octet_length(output_payload_json::text) <= 1048576) NOT VALID;
    END IF;
END
$sdkwork_agents_chat_payload_bounds$;

DO $sdkwork_agents_chat_payload_bounds_validate$
BEGIN
    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_session_item_content_size'
          AND conrelid = 'ai_agent_session_item'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE ai_agent_session_item
            VALIDATE CONSTRAINT ck_ai_agent_session_item_content_size;
    END IF;

    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_session_item_provider_payload_size'
          AND conrelid = 'ai_agent_session_item'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE ai_agent_session_item
            VALIDATE CONSTRAINT ck_ai_agent_session_item_provider_payload_size;
    END IF;

    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_turn_streaming_content_size'
          AND conrelid = 'ai_agent_turn'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE ai_agent_turn
            VALIDATE CONSTRAINT ck_ai_agent_turn_streaming_content_size;
    END IF;

    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_runtime_execution_input_payload_size'
          AND conrelid = 'ai_agent_runtime_execution'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE ai_agent_runtime_execution
            VALIDATE CONSTRAINT ck_ai_agent_runtime_execution_input_payload_size;
    END IF;

    IF EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_agent_runtime_execution_output_payload_size'
          AND conrelid = 'ai_agent_runtime_execution'::regclass
          AND NOT convalidated
    ) THEN
        ALTER TABLE ai_agent_runtime_execution
            VALIDATE CONSTRAINT ck_ai_agent_runtime_execution_output_payload_size;
    END IF;
END
$sdkwork_agents_chat_payload_bounds_validate$;

COMMIT;
