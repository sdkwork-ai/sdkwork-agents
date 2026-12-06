-- sdkwork:migration
-- id: 0018_expert_catalog_translation
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Drop the expert-catalog translation tables and the team category
--   association added by the up migration.
-- reversible: true
-- rollback: up-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP INDEX IF EXISTS idx_ai_expert_team_tenant_org_category;

ALTER TABLE ai_expert_team
    DROP CONSTRAINT IF EXISTS fk_ai_expert_team_category;

ALTER TABLE ai_expert_team
    DROP CONSTRAINT IF EXISTS ck_ai_expert_team_category_code;

ALTER TABLE ai_expert_team
    DROP COLUMN IF EXISTS category_code;

DROP INDEX IF EXISTS idx_ai_expert_translation_lookup;

DROP TABLE IF EXISTS ai_expert_translation;

DROP INDEX IF EXISTS idx_ai_agent_category_translation_lookup;

DROP TABLE IF EXISTS ai_agent_category_translation;

COMMIT;
