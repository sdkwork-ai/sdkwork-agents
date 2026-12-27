-- sdkwork:migration
-- id: 0032_turn_streaming_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_turn with the scoped 1:1 streaming checkpoint
--   detail row, backfill existing streaming checkpoints, and prepare the
--   read path to use the detail row while keeping the legacy hot-row column
--   readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_turn_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    turn_id VARCHAR(128) NOT NULL,
    streaming_content TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_turn_detail PRIMARY KEY (tenant_id, organization_id, turn_id),
    CONSTRAINT fk_ai_agent_turn_detail_turn FOREIGN KEY (tenant_id, organization_id, turn_id)
        REFERENCES ai_agent_turn (tenant_id, organization_id, turn_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_turn_detail_streaming_content_size CHECK (
        streaming_content IS NULL OR octet_length(streaming_content) <= 4194304
    )
);

INSERT INTO ai_agent_turn_detail (
    tenant_id,
    organization_id,
    turn_id,
    streaming_content,
    created_at,
    updated_at
)
SELECT
    turn.tenant_id,
    turn.organization_id,
    turn.turn_id,
    turn.streaming_content,
    turn.created_at,
    turn.updated_at
FROM ai_agent_turn AS turn
WHERE turn.streaming_content IS NOT NULL
  AND NOT EXISTS (
      SELECT 1
      FROM ai_agent_turn_detail AS detail
      WHERE detail.tenant_id = turn.tenant_id
        AND detail.organization_id = turn.organization_id
        AND detail.turn_id = turn.turn_id
  )
ON CONFLICT (tenant_id, organization_id, turn_id) DO NOTHING;

COMMIT;
