-- sdkwork:migration
-- id: 0015_expert_collection_kind
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Turn the expert collection tables into the unified featured-shelf
--   model. A shelf is either a single placement (`kind = 'item'`, exactly one
--   member) or a collection (`kind = 'collection'`, at least one member).
--   `collection` is the default so every seeded shelf keeps its meaning.
--
--   The migration also carries the presentation metadata the unified contract
--   needs and the pre-existing market schema could not express: the shelf
--   artwork reference, its visibility policy, the per-member copy override and
--   the "install with the collection" flag.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE ai_expert_collection
    ADD COLUMN IF NOT EXISTS kind VARCHAR(16) NOT NULL DEFAULT 'collection';

ALTER TABLE ai_expert_collection
    ADD COLUMN IF NOT EXISTS artwork_url VARCHAR(1024);

ALTER TABLE ai_expert_collection
    ADD COLUMN IF NOT EXISTS visibility VARCHAR(16) NOT NULL DEFAULT 'public';

ALTER TABLE ai_expert_collection
    ADD COLUMN IF NOT EXISTS allowed_role_codes_json JSONB NOT NULL DEFAULT '[]'::jsonb;

ALTER TABLE ai_expert_collection_item
    ADD COLUMN IF NOT EXISTS display_description VARCHAR(1000);

ALTER TABLE ai_expert_collection_item
    ADD COLUMN IF NOT EXISTS install_with_collection BOOLEAN NOT NULL DEFAULT TRUE;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_collection_kind'
          AND conrelid = 'ai_expert_collection'::regclass
    ) THEN
        ALTER TABLE ai_expert_collection
            ADD CONSTRAINT ck_ai_expert_collection_kind
            CHECK (kind IN ('item', 'collection'));
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_collection_visibility'
          AND conrelid = 'ai_expert_collection'::regclass
    ) THEN
        ALTER TABLE ai_expert_collection
            ADD CONSTRAINT ck_ai_expert_collection_visibility
            CHECK (visibility IN ('private', 'organization', 'tenant', 'public'));
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_collection_roles'
          AND conrelid = 'ai_expert_collection'::regclass
    ) THEN
        ALTER TABLE ai_expert_collection
            ADD CONSTRAINT ck_ai_expert_collection_roles
            CHECK (jsonb_typeof(allowed_role_codes_json) = 'array');
    END IF;
END
$$;

COMMIT;
