-- sdkwork:migration
-- id: 0017_expert_catalog_read_indexes (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

DROP INDEX IF EXISTS idx_ai_agent_expert_slug;
DROP INDEX IF EXISTS idx_ai_agent_expert_catalog_order;

COMMIT;
