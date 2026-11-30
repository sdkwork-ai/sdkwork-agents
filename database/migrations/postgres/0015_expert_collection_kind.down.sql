-- sdkwork:migration
-- id: 0015_expert_collection_kind
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Restore the pre-curation expert collection shape.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE ai_expert_collection
    DROP CONSTRAINT IF EXISTS ck_ai_expert_collection_roles;
ALTER TABLE ai_expert_collection
    DROP CONSTRAINT IF EXISTS ck_ai_expert_collection_visibility;
ALTER TABLE ai_expert_collection
    DROP CONSTRAINT IF EXISTS ck_ai_expert_collection_kind;

ALTER TABLE ai_expert_collection
    DROP COLUMN IF EXISTS allowed_role_codes_json;
ALTER TABLE ai_expert_collection
    DROP COLUMN IF EXISTS visibility;
ALTER TABLE ai_expert_collection
    DROP COLUMN IF EXISTS artwork_url;
ALTER TABLE ai_expert_collection
    DROP COLUMN IF EXISTS kind;

ALTER TABLE ai_expert_collection_item
    DROP COLUMN IF EXISTS install_with_collection;
ALTER TABLE ai_expert_collection_item
    DROP COLUMN IF EXISTS display_description;

COMMIT;
