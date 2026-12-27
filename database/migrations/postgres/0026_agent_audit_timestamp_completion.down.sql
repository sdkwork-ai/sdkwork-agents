-- sdkwork:migration-down
-- id: 0026_agent_audit_timestamp_completion
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Remove the audit timestamp columns added by 0026.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent_webhook_delivery
    DROP COLUMN IF EXISTS updated_at;

ALTER TABLE ai_agent_version
    DROP COLUMN IF EXISTS updated_at;

ALTER TABLE ai_agent_runtime_execution
    DROP COLUMN IF EXISTS updated_at,
    DROP COLUMN IF EXISTS created_at;

COMMIT;
