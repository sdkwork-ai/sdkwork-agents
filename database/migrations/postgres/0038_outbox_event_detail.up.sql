-- sdkwork:migration
-- id: 0038_outbox_event_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_outbox_event with the scoped 1:1 payload/headers
--   detail row and backfill existing events while keeping legacy hot-row
--   columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_outbox_event_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    event_id VARCHAR(128) NOT NULL,
    payload_json JSONB NOT NULL,
    headers_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_outbox_event_detail
        PRIMARY KEY (tenant_id, organization_id, event_id),
    CONSTRAINT fk_ai_agent_outbox_event_detail_event
        FOREIGN KEY (tenant_id, organization_id, event_id)
        REFERENCES ai_agent_outbox_event (tenant_id, organization_id, event_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_outbox_event_detail_payload CHECK (
        jsonb_typeof(payload_json) = 'object'
        AND jsonb_typeof(headers_json) = 'object'
    ),
    CONSTRAINT ck_ai_agent_outbox_event_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 2097152
    ),
    CONSTRAINT ck_ai_agent_outbox_event_detail_headers_size CHECK (
        octet_length(headers_json::text) <= 65536
    )
);

INSERT INTO ai_agent_outbox_event_detail (
    tenant_id,
    organization_id,
    event_id,
    payload_json,
    headers_json,
    created_at,
    updated_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.event_id,
    event.payload_json,
    event.headers_json,
    event.created_at,
    event.updated_at
FROM ai_agent_outbox_event AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_outbox_event_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.event_id = event.event_id
)
ON CONFLICT (tenant_id, organization_id, event_id) DO NOTHING;

COMMIT;
