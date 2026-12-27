-- sdkwork:migration-down
-- id: 0027_model_configuration_profile_timestamptz
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Restore the legacy TEXT instant columns on
--   ai_agent_model_configuration_profile.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '300s';

ALTER TABLE ai_agent_model_configuration_profile
    ALTER COLUMN created_at DROP DEFAULT,
    ALTER COLUMN created_at TYPE TEXT USING to_char(created_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"'),
    ALTER COLUMN updated_at DROP DEFAULT,
    ALTER COLUMN updated_at TYPE TEXT USING to_char(updated_at AT TIME ZONE 'UTC', 'YYYY-MM-DD"T"HH24:MI:SS"Z"');

COMMIT;
