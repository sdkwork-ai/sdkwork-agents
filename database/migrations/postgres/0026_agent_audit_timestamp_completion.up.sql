-- sdkwork:migration
-- id: 0026_agent_audit_timestamp_completion
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Complete the standard audit timestamp columns for the tenant
--   execution, immutable version snapshot, and webhook delivery tables:
--   add created_at/updated_at where missing and backfill historical rows from
--   their recorded lifecycle timestamps instead of fabricating wall-clock data.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent_runtime_execution
    ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ;

UPDATE ai_agent_runtime_execution
SET created_at = COALESCE(created_at, requested_at),
    updated_at = COALESCE(updated_at, completed_at, requested_at)
WHERE created_at IS NULL OR updated_at IS NULL;

ALTER TABLE ai_agent_runtime_execution
    ALTER COLUMN created_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN created_at SET NOT NULL,
    ALTER COLUMN updated_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN updated_at SET NOT NULL;

ALTER TABLE ai_agent_version
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ;

UPDATE ai_agent_version
SET updated_at = COALESCE(updated_at, created_at)
WHERE updated_at IS NULL;

ALTER TABLE ai_agent_version
    ALTER COLUMN updated_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN updated_at SET NOT NULL;

ALTER TABLE ai_agent_webhook_delivery
    ADD COLUMN IF NOT EXISTS updated_at TIMESTAMPTZ;

UPDATE ai_agent_webhook_delivery
SET updated_at = COALESCE(updated_at, completed_at, created_at)
WHERE updated_at IS NULL;

ALTER TABLE ai_agent_webhook_delivery
    ALTER COLUMN updated_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN updated_at SET NOT NULL;

COMMIT;
