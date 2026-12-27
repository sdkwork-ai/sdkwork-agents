-- sdkwork:migration
-- id: 0033_session_item_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_session_item with the scoped 1:1 payload detail
--   row and backfill existing content, tool argument/result, and provider
--   payloads while keeping legacy hot-row columns readable during the
--   compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_session_item_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    item_id VARCHAR(128) NOT NULL,
    content TEXT,
    tool_arguments_json JSONB,
    tool_result_json JSONB,
    provider_payload_json JSONB,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_session_item_detail
        PRIMARY KEY (tenant_id, organization_id, item_id),
    CONSTRAINT fk_ai_agent_session_item_detail_item
        FOREIGN KEY (tenant_id, organization_id, item_id)
        REFERENCES ai_agent_session_item (tenant_id, organization_id, item_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_session_item_detail_content_size CHECK (
        content IS NULL OR octet_length(content) <= 262144
    ),
    CONSTRAINT ck_ai_agent_session_item_detail_tool_arguments_size CHECK (
        tool_arguments_json IS NULL OR octet_length(tool_arguments_json::text) <= 262144
    ),
    CONSTRAINT ck_ai_agent_session_item_detail_tool_result_size CHECK (
        tool_result_json IS NULL OR octet_length(tool_result_json::text) <= 1048576
    ),
    CONSTRAINT ck_ai_agent_session_item_detail_provider_payload_size CHECK (
        provider_payload_json IS NULL OR octet_length(provider_payload_json::text) <= 1048576
    )
);

INSERT INTO ai_agent_session_item_detail (
    tenant_id,
    organization_id,
    item_id,
    content,
    tool_arguments_json,
    tool_result_json,
    provider_payload_json,
    created_at,
    updated_at
)
SELECT
    item.tenant_id,
    item.organization_id,
    item.item_id,
    item.content,
    item.tool_arguments_json,
    item.tool_result_json,
    item.provider_payload_json,
    item.created_at,
    item.updated_at
FROM ai_agent_session_item AS item
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_session_item_detail AS detail
    WHERE detail.tenant_id = item.tenant_id
      AND detail.organization_id = item.organization_id
      AND detail.item_id = item.item_id
)
ON CONFLICT (tenant_id, organization_id, item_id) DO NOTHING;

COMMIT;
