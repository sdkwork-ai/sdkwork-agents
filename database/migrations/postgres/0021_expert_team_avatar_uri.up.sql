-- sdkwork:migration
-- id: 0021_expert_team_avatar_uri
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Give an expert team its own avatar. `avatar_uri` holds the team's
--   avatar locator: a Drive node reference (`drive://spaces/<space>/nodes/<node>`,
--   the form the administration consoles upload through Drive) or an `https://`
--   URL for a CDN-hosted seeded image. NULL means the team carries no uploaded
--   avatar and every client renders its deterministic fallback (the team's
--   name initial in a stable tint, or the member glyph set) — the column is
--   deliberately nullable so pre-existing seeded and tenant teams converge
--   without a backfill, and no placeholder image is ever invented here.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE ai_expert_team
    ADD COLUMN IF NOT EXISTS avatar_uri VARCHAR(2048);

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_team_avatar_uri'
          AND conrelid = 'ai_expert_team'::regclass
    ) THEN
        ALTER TABLE ai_expert_team
            ADD CONSTRAINT ck_ai_expert_team_avatar_uri
            CHECK (
                avatar_uri IS NULL
                OR (
                    char_length(avatar_uri) <= 2048
                    AND (
                        avatar_uri ~ '^drive://spaces/[^/[:space:]]+/nodes/[^/[:space:]]+$'
                        OR avatar_uri ~ '^https://[^[:space:]]+$'
                    )
                )
            );
    END IF;
END
$$;

-- A blank locator can never be a real avatar: converge any legacy blank to
-- NULL (the honest "no avatar" state) instead of failing the constraint.
UPDATE ai_expert_team
SET avatar_uri = NULL
WHERE avatar_uri IS NOT NULL AND char_length(BTRIM(avatar_uri)) = 0;

COMMIT;
