-- sdkwork:migration
-- id: 0034_turn_input_queue_entry_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_turn_input_queue_entry with the scoped 1:1 payload
--   detail row and backfill existing content, attachment metadata, and Drive
--   references while keeping legacy hot-row columns readable during the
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

CREATE TABLE IF NOT EXISTS ai_agent_turn_input_queue_entry_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    session_id VARCHAR(128) NOT NULL,
    queue_entry_id VARCHAR(128) NOT NULL,
    content TEXT NOT NULL,
    attachment_names_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    drive_refs_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_turn_input_queue_entry_detail
        PRIMARY KEY (tenant_id, organization_id, session_id, queue_entry_id),
    CONSTRAINT fk_ai_agent_turn_input_queue_entry_detail_entry
        FOREIGN KEY (tenant_id, organization_id, session_id, queue_entry_id)
        REFERENCES ai_agent_turn_input_queue_entry (
            tenant_id, organization_id, session_id, queue_entry_id
        ) ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_turn_input_queue_entry_detail_content CHECK (
        octet_length(BTRIM(content)) > 0 AND octet_length(content) <= 262144
    ),
    CONSTRAINT ck_ai_agent_turn_input_queue_entry_detail_attachments_size CHECK (
        octet_length(attachment_names_json::text) <= 65536
    ),
    CONSTRAINT ck_ai_agent_turn_input_queue_entry_detail_drive_refs_size CHECK (
        octet_length(drive_refs_json::text) <= 65536
    )
);

INSERT INTO ai_agent_turn_input_queue_entry_detail (
    tenant_id,
    organization_id,
    session_id,
    queue_entry_id,
    content,
    attachment_names_json,
    drive_refs_json,
    created_at,
    updated_at
)
SELECT
    entry.tenant_id,
    entry.organization_id,
    entry.session_id,
    entry.queue_entry_id,
    entry.content,
    entry.attachment_names_json,
    entry.drive_refs_json,
    entry.created_at,
    entry.updated_at
FROM ai_agent_turn_input_queue_entry AS entry
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_turn_input_queue_entry_detail AS detail
    WHERE detail.tenant_id = entry.tenant_id
      AND detail.organization_id = entry.organization_id
      AND detail.session_id = entry.session_id
      AND detail.queue_entry_id = entry.queue_entry_id
)
ON CONFLICT (tenant_id, organization_id, session_id, queue_entry_id) DO NOTHING;

COMMIT;
