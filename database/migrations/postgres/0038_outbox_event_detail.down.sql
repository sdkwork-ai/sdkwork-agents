-- sdkwork:migration-down
-- id: 0038_outbox_event_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the outbox event payload detail side table. Legacy hot-row
--   payload/headers columns remain dual-written, so rollback loses no events.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_outbox_event_detail;

COMMIT;
