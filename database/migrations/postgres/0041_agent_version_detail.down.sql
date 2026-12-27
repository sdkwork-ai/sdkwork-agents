-- sdkwork:migration-down
-- id: 0041_agent_version_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the agent version snapshot payload detail side table. The
--   legacy hot-row columns remain dual-written, so rollback loses no version
--   snapshot data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_version_detail;

COMMIT;
