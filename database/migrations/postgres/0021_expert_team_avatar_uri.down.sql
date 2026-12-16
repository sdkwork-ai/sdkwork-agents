-- sdkwork:migration
-- id: 0021_expert_team_avatar_uri (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

ALTER TABLE ai_expert_team
    DROP CONSTRAINT IF EXISTS ck_ai_expert_team_avatar_uri;

ALTER TABLE ai_expert_team
    DROP COLUMN IF EXISTS avatar_uri;

COMMIT;
