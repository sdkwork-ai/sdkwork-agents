-- sdkwork:migration
-- id: 0016_expert_team_allowed_role_codes (rollback)
-- engine: postgres
-- module: sdkwork-agents

BEGIN;

DROP INDEX IF EXISTS idx_ai_expert_team_allowed_roles;

ALTER TABLE ai_expert_team
    DROP CONSTRAINT IF EXISTS ck_ai_expert_team_allowed_roles_json;

ALTER TABLE ai_expert_team
    DROP COLUMN IF EXISTS allowed_role_codes;

COMMIT;
