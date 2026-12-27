-- sdkwork:migration-down
-- id: 0035_interaction_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the interaction payload detail side table. Legacy hot-row
--   payload columns remain dual-written, so rollback loses no interaction data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_interaction_detail;

COMMIT;
