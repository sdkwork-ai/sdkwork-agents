-- sdkwork:migration
-- id: 0023_expert_public_market_publication
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Drop the expert public-market publication tracking columns.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

DROP INDEX IF EXISTS idx_ai_agent_public_market_source;

ALTER TABLE ai_agent
    DROP COLUMN IF EXISTS public_market_source_agent_id,
    DROP COLUMN IF EXISTS public_market_source_organization_id,
    DROP COLUMN IF EXISTS public_market_public_id;

COMMIT;
