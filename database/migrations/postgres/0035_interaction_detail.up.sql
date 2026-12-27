-- sdkwork:migration
-- id: 0035_interaction_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_interaction with the scoped 1:1 prompt/options/
--   request/resolution payload detail row and backfill existing payloads while
--   keeping legacy hot-row columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_interaction_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    session_id VARCHAR(128) NOT NULL,
    interaction_id VARCHAR(128) NOT NULL,
    prompt TEXT NOT NULL,
    options_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    request_json JSONB,
    resolution_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_interaction_detail
        PRIMARY KEY (tenant_id, organization_id, session_id, interaction_id),
    CONSTRAINT fk_ai_agent_interaction_detail_interaction
        FOREIGN KEY (tenant_id, organization_id, session_id, interaction_id)
        REFERENCES ai_agent_interaction (
            tenant_id, organization_id, session_id, interaction_id
        ) ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_interaction_detail_prompt_size CHECK (
        octet_length(prompt) <= 262144
    ),
    CONSTRAINT ck_ai_agent_interaction_detail_options CHECK (
        jsonb_typeof(options_json) = 'array' AND octet_length(options_json::text) <= 65536
    ),
    CONSTRAINT ck_ai_agent_interaction_detail_request CHECK (
        request_json IS NULL
        OR (jsonb_typeof(request_json) = 'object' AND octet_length(request_json::text) <= 65536)
    ),
    CONSTRAINT ck_ai_agent_interaction_detail_resolution CHECK (
        resolution_json IS NULL
        OR (jsonb_typeof(resolution_json) = 'object' AND octet_length(resolution_json::text) <= 65536)
    )
);

INSERT INTO ai_agent_interaction_detail (
    tenant_id,
    organization_id,
    session_id,
    interaction_id,
    prompt,
    options_json,
    request_json,
    resolution_json,
    created_at,
    updated_at
)
SELECT
    interaction.tenant_id,
    interaction.organization_id,
    interaction.session_id,
    interaction.interaction_id,
    interaction.prompt,
    interaction.options_json,
    interaction.request_json,
    interaction.resolution_json,
    interaction.created_at,
    interaction.updated_at
FROM ai_agent_interaction AS interaction
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_interaction_detail AS detail
    WHERE detail.tenant_id = interaction.tenant_id
      AND detail.organization_id = interaction.organization_id
      AND detail.session_id = interaction.session_id
      AND detail.interaction_id = interaction.interaction_id
)
ON CONFLICT (tenant_id, organization_id, session_id, interaction_id) DO NOTHING;

COMMIT;
