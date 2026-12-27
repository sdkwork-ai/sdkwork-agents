-- sdkwork:migration
-- id: 0036_task_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_task with the scoped 1:1 prompt and metadata
--   payload detail row, backfill existing tasks, and keep legacy hot-row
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

CREATE TABLE IF NOT EXISTS ai_agent_task_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    task_id VARCHAR(128) NOT NULL,
    prompt TEXT NOT NULL,
    metadata_json JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_task_detail
        PRIMARY KEY (tenant_id, organization_id, task_id),
    CONSTRAINT fk_ai_agent_task_detail_task
        FOREIGN KEY (tenant_id, organization_id, task_id)
        REFERENCES ai_agent_task (tenant_id, organization_id, task_id)
        ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_task_detail_prompt_size CHECK (
        octet_length(prompt) <= 262144
    ),
    CONSTRAINT ck_ai_agent_task_detail_metadata CHECK (
        jsonb_typeof(metadata_json) = 'object' AND octet_length(metadata_json::text) <= 65536
    )
);

INSERT INTO ai_agent_task_detail (
    tenant_id,
    organization_id,
    task_id,
    prompt,
    metadata_json,
    created_at,
    updated_at
)
SELECT
    task.tenant_id,
    task.organization_id,
    task.task_id,
    task.prompt,
    task.metadata_json,
    task.created_at,
    task.updated_at
FROM ai_agent_task AS task
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_task_detail AS detail
    WHERE detail.tenant_id = task.tenant_id
      AND detail.organization_id = task.organization_id
      AND detail.task_id = task.task_id
)
ON CONFLICT (tenant_id, organization_id, task_id) DO NOTHING;

COMMIT;
