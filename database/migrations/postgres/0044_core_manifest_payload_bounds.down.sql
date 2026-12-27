-- sdkwork:migration-down
-- id: 0044_core_manifest_payload_bounds
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the core manifest/intent/webhook/tool payload byte-budget
--   constraints added by 0044.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent DROP CONSTRAINT IF EXISTS ck_ai_agent_manifest_json_size;
ALTER TABLE ai_agent DROP CONSTRAINT IF EXISTS ck_ai_agent_default_intent_json_size;
ALTER TABLE ai_agent_version DROP CONSTRAINT IF EXISTS ck_ai_agent_version_manifest_size;
ALTER TABLE ai_agent_version DROP CONSTRAINT IF EXISTS ck_ai_agent_version_default_intent_size;
ALTER TABLE ai_agent_webhook_subscription
    DROP CONSTRAINT IF EXISTS ck_ai_agent_webhook_subscription_event_types_size;
ALTER TABLE ai_agent_tool_configuration
    DROP CONSTRAINT IF EXISTS ck_ai_agent_tool_configuration_default_arguments_size;

COMMIT;
