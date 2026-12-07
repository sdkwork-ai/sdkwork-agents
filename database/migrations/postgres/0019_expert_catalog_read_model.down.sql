-- sdkwork:migration
-- id: 0019_expert_catalog_read_model (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

DROP INDEX IF EXISTS idx_ai_expert_translation_by_expert;
DROP INDEX IF EXISTS idx_ai_agent_expert_slug_gen;

ALTER TABLE ai_agent
    DROP COLUMN IF EXISTS expert_division_code,
    DROP COLUMN IF EXISTS expert_emoji,
    DROP COLUMN IF EXISTS expert_slug;

COMMIT;
