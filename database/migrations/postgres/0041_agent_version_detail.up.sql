-- sdkwork:migration
-- id: 0041_agent_version_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_version with the scoped 1:1 manifest/intent
--   payload detail row and backfill existing snapshots while keeping the
--   legacy hot-row columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_version_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    agent_id VARCHAR(128) NOT NULL,
    version_id VARCHAR(128) NOT NULL,
    manifest_json JSONB NOT NULL,
    default_code_task_intent_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_version_detail
        PRIMARY KEY (tenant_id, organization_id, agent_id, version_id),
    CONSTRAINT fk_ai_agent_version_detail_version
        FOREIGN KEY (tenant_id, organization_id, agent_id, version_id)
        REFERENCES ai_agent_version (tenant_id, organization_id, agent_id, version_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_version_detail_manifest_size CHECK (
        octet_length(manifest_json::text) <= 1048576
    ),
    CONSTRAINT ck_ai_agent_version_detail_intent_size CHECK (
        default_code_task_intent_json IS NULL
        OR octet_length(default_code_task_intent_json::text) <= 262144
    )
);

INSERT INTO ai_agent_version_detail (
    tenant_id,
    organization_id,
    agent_id,
    version_id,
    manifest_json,
    default_code_task_intent_json,
    created_at,
    updated_at
)
SELECT
    version.tenant_id,
    version.organization_id,
    version.agent_id,
    version.version_id,
    version.manifest_json,
    version.default_code_task_intent_json,
    version.created_at,
    version.updated_at
FROM ai_agent_version AS version
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_version_detail AS detail
    WHERE detail.tenant_id = version.tenant_id
      AND detail.organization_id = version.organization_id
      AND detail.agent_id = version.agent_id
      AND detail.version_id = version.version_id
)
ON CONFLICT (tenant_id, organization_id, agent_id, version_id) DO NOTHING;

COMMIT;
