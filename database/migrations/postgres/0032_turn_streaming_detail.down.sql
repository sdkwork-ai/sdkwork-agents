-- sdkwork:migration-down
-- id: 0032_turn_streaming_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the Turn streaming detail side table. The legacy hot-row
--   streaming column remains dual-written, so rollback loses no checkpoint.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_turn_detail;

COMMIT;
