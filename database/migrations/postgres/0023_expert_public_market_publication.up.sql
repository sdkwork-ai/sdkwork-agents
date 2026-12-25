-- sdkwork:migration
-- id: 0023_expert_public_market_publication
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Track organization-published public-market expert clones. The
--   source expert row stores the active public clone id and the tenant-global
--   clone records the source organization and agent row id so an organization
--   can unpublish only its own published copy.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table
-- lock_timeout: 5s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE ai_agent
    ADD COLUMN IF NOT EXISTS public_market_public_id BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS public_market_source_organization_id BIGINT NOT NULL DEFAULT 0,
    ADD COLUMN IF NOT EXISTS public_market_source_agent_id BIGINT NOT NULL DEFAULT 0;

CREATE INDEX IF NOT EXISTS idx_ai_agent_public_market_source
    ON ai_agent (tenant_id, organization_id, public_market_source_organization_id, public_market_source_agent_id)
    WHERE deleted_at IS NULL;

COMMIT;
