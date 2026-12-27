-- sdkwork:migration-down
-- id: 0036_task_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the scheduled task payload detail side table. Legacy hot-row
--   prompt/metadata columns remain dual-written, so rollback loses no data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_task_detail;

COMMIT;
