-- sdkwork:migration
-- id: 0017_expert_catalog_read_indexes
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Cover the expert catalog read path. An expert is an ordinary
--   `ai_agent` row flagged by `manifest_json->>'domain' = 'experts'`, so every
--   catalog page, detail read and division count had to scan the whole tenant's
--   agent population and detoast every `manifest_json` to find the ~331 experts.
--   The partial expression indexes below restrict the scan to the expert rows
--   and, for the list, already deliver the catalog order `(display_name,
--   agent_id)`, so pagination stops depending on how many agents the tenant owns.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

-- `PostgresExpertCatalogStore::experts` / `divisions`: ordered catalog read.
CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_catalog_order
    ON ai_agent (tenant_id, organization_id, display_name, agent_id)
    WHERE deleted_at IS NULL
      AND status = 1
      AND manifest_json->>'domain' = 'experts'
      AND manifest_json->>'manifest_type' = 'agent';

-- `PostgresExpertCatalogStore::expert`: detail lookup by catalog slug.
CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_slug
    ON ai_agent (tenant_id, organization_id, (manifest_json #>> '{expert,slug}'))
    WHERE deleted_at IS NULL
      AND status = 1
      AND manifest_json->>'domain' = 'experts';

COMMIT;
