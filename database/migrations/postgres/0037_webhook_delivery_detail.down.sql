-- sdkwork:migration-down
-- id: 0037_webhook_delivery_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the webhook delivery payload detail side table. Legacy
--   hot-row payload columns remain dual-written, so rollback loses no data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_webhook_delivery_detail;

COMMIT;
