-- sdkwork:migration
-- id: 0016_expert_team_allowed_role_codes
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Assign expert teams to IAM roles. `allowed_role_codes` holds the
--   role codes allowed to see a team; an empty array (the default) means every
--   role. The app expert market hides a restricted team from viewers holding
--   none of its codes when the tenant's role restriction switch is on; the
--   backend administration mirror always lists every team.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE ai_expert_team
    ADD COLUMN IF NOT EXISTS allowed_role_codes JSONB NOT NULL DEFAULT '[]'::jsonb;

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_team_allowed_roles_json'
          AND conrelid = 'ai_expert_team'::regclass
    ) THEN
        ALTER TABLE ai_expert_team
            ADD CONSTRAINT ck_ai_expert_team_allowed_roles_json
            CHECK (jsonb_typeof(allowed_role_codes) = 'array');
    END IF;
END
$$;

UPDATE ai_expert_team
SET allowed_role_codes = '[]'::jsonb
WHERE allowed_role_codes IS NULL OR jsonb_typeof(allowed_role_codes) <> 'array';

CREATE INDEX IF NOT EXISTS idx_ai_expert_team_allowed_roles
    ON ai_expert_team USING GIN (allowed_role_codes);

COMMIT;
