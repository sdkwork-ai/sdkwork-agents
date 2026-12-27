-- sdkwork:migration-down
-- id: 0031_runtime_execution_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the runtime execution detail side table. Legacy hot-row
--   payload columns remain intact, so rollback never loses payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_runtime_execution_detail;

COMMIT;
