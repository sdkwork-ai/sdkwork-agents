-- sdkwork:migration
-- id: 0039_audit_event_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_audit_event with the scoped 1:1 payload detail
--   row and backfill existing sanitized payloads while keeping the legacy
--   hot-row column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table and index
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_agent_audit_event_scope_id
    ON ai_agent_audit_event (tenant_id, organization_id, id);

CREATE TABLE IF NOT EXISTS ai_agent_audit_event_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    audit_event_id BIGINT NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_audit_event_detail
        PRIMARY KEY (tenant_id, organization_id, audit_event_id),
    CONSTRAINT fk_ai_agent_audit_event_detail_event
        FOREIGN KEY (tenant_id, organization_id, audit_event_id)
        REFERENCES ai_agent_audit_event (tenant_id, organization_id, id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_audit_event_detail_payload CHECK (
        jsonb_typeof(payload_json) = 'object' AND octet_length(payload_json::text) <= 65536
    )
);

INSERT INTO ai_agent_audit_event_detail (
    tenant_id,
    organization_id,
    audit_event_id,
    payload_json,
    created_at
)
SELECT
    event.tenant_id,
    event.organization_id,
    event.id,
    event.payload_json,
    event.created_at
FROM ai_agent_audit_event AS event
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_audit_event_detail AS detail
    WHERE detail.tenant_id = event.tenant_id
      AND detail.organization_id = event.organization_id
      AND detail.audit_event_id = event.id
)
ON CONFLICT (tenant_id, organization_id, audit_event_id) DO NOTHING;

COMMIT;
