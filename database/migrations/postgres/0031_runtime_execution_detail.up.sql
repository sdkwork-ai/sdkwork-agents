-- sdkwork:migration
-- id: 0031_runtime_execution_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_runtime_execution into a hot row plus one scoped
--   1:1 payload detail row, backfill existing execution payloads, and keep the
--   legacy hot columns readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while building the detail table/indexless PK
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_runtime_execution_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    agent_id VARCHAR(128) NOT NULL,
    execution_id VARCHAR(128) NOT NULL,
    input_payload_json JSONB NOT NULL,
    output_payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_runtime_execution_detail PRIMARY KEY (
        tenant_id, organization_id, agent_id, execution_id
    ),
    CONSTRAINT fk_ai_agent_runtime_execution_detail_execution FOREIGN KEY (
        tenant_id, organization_id, agent_id, execution_id
    ) REFERENCES ai_agent_runtime_execution (
        tenant_id, organization_id, agent_id, execution_id
    ) ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_runtime_execution_detail_input_payload_size CHECK (
        octet_length(input_payload_json::text) <= 1048576
    ),
    CONSTRAINT ck_ai_agent_runtime_execution_detail_output_payload_size CHECK (
        octet_length(output_payload_json::text) <= 1048576
    )
);

-- Bounded deterministic backfill for previously initialized shared schemas.
-- The parent unique constraint makes this idempotent; fresh baseline installs
-- have no parent rows yet and no-op.
INSERT INTO ai_agent_runtime_execution_detail (
    tenant_id,
    organization_id,
    agent_id,
    execution_id,
    input_payload_json,
    output_payload_json,
    created_at,
    updated_at
)
SELECT
    tenant_id,
    organization_id,
    agent_id,
    execution_id,
    input_payload_json,
    output_payload_json,
    created_at,
    updated_at
FROM ai_agent_runtime_execution
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_runtime_execution_detail AS detail
    WHERE detail.tenant_id = ai_agent_runtime_execution.tenant_id
      AND detail.organization_id = ai_agent_runtime_execution.organization_id
      AND detail.agent_id = ai_agent_runtime_execution.agent_id
      AND detail.execution_id = ai_agent_runtime_execution.execution_id
)
ON CONFLICT (tenant_id, organization_id, agent_id, execution_id) DO NOTHING;

COMMIT;
