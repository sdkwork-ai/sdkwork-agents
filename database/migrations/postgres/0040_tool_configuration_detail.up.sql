-- sdkwork:migration
-- id: 0040_tool_configuration_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_tool_configuration with the scoped 1:1 default
--   arguments payload detail row and backfill existing configurations while
--   keeping the legacy hot-row column readable during the compatibility
--   window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_tool_configuration_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    tool_id VARCHAR(160) NOT NULL,
    default_arguments_json TEXT NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_tool_configuration_detail
        PRIMARY KEY (tenant_id, organization_id, tool_id),
    CONSTRAINT fk_ai_agent_tool_configuration_detail_configuration
        FOREIGN KEY (tenant_id, organization_id, tool_id)
        REFERENCES ai_agent_tool_configuration (tenant_id, organization_id, tool_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_tool_configuration_detail_arguments_size CHECK (
        octet_length(default_arguments_json) <= 262144
    )
);

INSERT INTO ai_agent_tool_configuration_detail (
    tenant_id,
    organization_id,
    tool_id,
    default_arguments_json,
    created_at,
    updated_at
)
SELECT
    configuration.tenant_id,
    configuration.organization_id,
    configuration.tool_id,
    configuration.default_arguments_json,
    configuration.created_at,
    configuration.updated_at
FROM ai_agent_tool_configuration AS configuration
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_tool_configuration_detail AS detail
    WHERE detail.tenant_id = configuration.tenant_id
      AND detail.organization_id = configuration.organization_id
      AND detail.tool_id = configuration.tool_id
)
ON CONFLICT (tenant_id, organization_id, tool_id) DO NOTHING;

COMMIT;
