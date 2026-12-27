-- sdkwork:migration
-- id: 0027_model_configuration_profile_timestamptz
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Replace the legacy TEXT created_at/updated_at columns on
--   ai_agent_model_configuration_profile with TIMESTAMPTZ so persisted
--   instants use the standard database time type. Existing RFC3339 text
--   values are parsed explicitly; blank values are quarantined to now() rather
--   than failing the schema upgrade.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: table rewrite for the type change
-- lock_timeout: 5s
-- statement_timeout: 300s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '300s';

DO $$
DECLARE
    column_type text;
BEGIN
    SELECT data_type INTO column_type
    FROM information_schema.columns
    WHERE table_schema = current_schema()
      AND table_name = 'ai_agent_model_configuration_profile'
      AND column_name = 'created_at';

    IF column_type IS DISTINCT FROM 'timestamp with time zone' THEN
        ALTER TABLE ai_agent_model_configuration_profile
            ALTER COLUMN created_at TYPE TIMESTAMPTZ
            USING COALESCE(NULLIF(BTRIM(created_at::text), '')::timestamptz, CURRENT_TIMESTAMP);
    END IF;

    SELECT data_type INTO column_type
    FROM information_schema.columns
    WHERE table_schema = current_schema()
      AND table_name = 'ai_agent_model_configuration_profile'
      AND column_name = 'updated_at';

    IF column_type IS DISTINCT FROM 'timestamp with time zone' THEN
        ALTER TABLE ai_agent_model_configuration_profile
            ALTER COLUMN updated_at TYPE TIMESTAMPTZ
            USING COALESCE(NULLIF(BTRIM(updated_at::text), '')::timestamptz, CURRENT_TIMESTAMP);
    END IF;
END
$$;

ALTER TABLE ai_agent_model_configuration_profile
    ALTER COLUMN created_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN created_at SET NOT NULL,
    ALTER COLUMN updated_at SET DEFAULT CURRENT_TIMESTAMP,
    ALTER COLUMN updated_at SET NOT NULL;

COMMIT;
