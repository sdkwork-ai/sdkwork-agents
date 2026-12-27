-- sdkwork:migration
-- id: 0042_model_configuration_profile_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_model_configuration_profile with the scoped 1:1
--   configuration/secret-bindings payload detail row and backfill existing
--   profiles while keeping the legacy hot-row columns readable during the
--   compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the scoped uniqueness index and
--   detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'uk_ai_agent_model_configuration_profile_scope_id'
          AND conrelid = 'ai_agent_model_configuration_profile'::regclass
    ) THEN
        ALTER TABLE ai_agent_model_configuration_profile
            ADD CONSTRAINT uk_ai_agent_model_configuration_profile_scope_id
            UNIQUE (tenant_id, organization_id, owner_user_id, profile_id);
    END IF;
END
$$;

CREATE TABLE IF NOT EXISTS ai_agent_model_configuration_profile_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    owner_user_id BIGINT NOT NULL DEFAULT 0,
    profile_id TEXT NOT NULL,
    configuration_json TEXT NOT NULL DEFAULT '{}',
    secret_bindings_json TEXT NOT NULL DEFAULT '[]',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_model_configuration_profile_detail
        PRIMARY KEY (tenant_id, organization_id, owner_user_id, profile_id),
    CONSTRAINT fk_ai_agent_model_configuration_profile_detail_profile
        FOREIGN KEY (tenant_id, organization_id, owner_user_id, profile_id)
        REFERENCES ai_agent_model_configuration_profile (
            tenant_id, organization_id, owner_user_id, profile_id
        ) ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_model_configuration_profile_detail_configuration_size CHECK (
        octet_length(configuration_json) <= 1048576
    ),
    CONSTRAINT ck_ai_agent_model_configuration_profile_detail_secret_bindings_size CHECK (
        octet_length(secret_bindings_json) <= 262144
    )
);

INSERT INTO ai_agent_model_configuration_profile_detail (
    tenant_id,
    organization_id,
    owner_user_id,
    profile_id,
    configuration_json,
    secret_bindings_json,
    created_at,
    updated_at
)
SELECT
    profile.tenant_id,
    profile.organization_id,
    profile.owner_user_id,
    profile.profile_id,
    profile.configuration_json,
    profile.secret_bindings_json,
    profile.created_at,
    profile.updated_at
FROM ai_agent_model_configuration_profile AS profile
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_model_configuration_profile_detail AS detail
    WHERE detail.tenant_id = profile.tenant_id
      AND detail.organization_id = profile.organization_id
      AND detail.owner_user_id = profile.owner_user_id
      AND detail.profile_id = profile.profile_id
)
ON CONFLICT (tenant_id, organization_id, owner_user_id, profile_id) DO NOTHING;

COMMIT;
