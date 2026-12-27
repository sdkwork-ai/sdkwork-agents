-- sdkwork:migration-down
-- id: 0034_turn_input_queue_entry_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the queued Turn input payload detail side table. Legacy
--   hot-row payload columns remain dual-written, so rollback loses no content.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_turn_input_queue_entry_detail;

COMMIT;
