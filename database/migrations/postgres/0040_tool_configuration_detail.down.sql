-- sdkwork:migration-down
-- id: 0040_tool_configuration_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the tool configuration default arguments detail side table.
--   The legacy hot-row column remains dual-written, so rollback loses no
--   configuration payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_tool_configuration_detail;

COMMIT;
