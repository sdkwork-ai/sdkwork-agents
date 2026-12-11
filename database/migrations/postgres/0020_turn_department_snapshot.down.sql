-- sdkwork:migration
-- id: 0020_turn_department_snapshot (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

DROP INDEX IF EXISTS idx_ai_agent_turn_department;

ALTER TABLE ai_agent_turn
    DROP COLUMN IF EXISTS department_id;

COMMIT;
