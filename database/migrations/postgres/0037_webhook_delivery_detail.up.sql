-- sdkwork:migration
-- id: 0037_webhook_delivery_detail
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Expand ai_agent_webhook_delivery with the scoped 1:1 payload
--   detail row and backfill existing event payloads while keeping the legacy
--   hot-row payload column readable during the compatibility window.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: SHARE UPDATE EXCLUSIVE while creating the detail table
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

CREATE TABLE IF NOT EXISTS ai_agent_webhook_delivery_detail (
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    webhook_id VARCHAR(128) NOT NULL,
    delivery_id VARCHAR(128) NOT NULL,
    payload_json JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP,
    CONSTRAINT pk_ai_agent_webhook_delivery_detail
        PRIMARY KEY (tenant_id, organization_id, webhook_id, delivery_id),
    CONSTRAINT fk_ai_agent_webhook_delivery_detail_delivery
        FOREIGN KEY (tenant_id, organization_id, webhook_id, delivery_id)
        REFERENCES ai_agent_webhook_delivery (
            tenant_id, organization_id, webhook_id, delivery_id
        ) ON DELETE CASCADE,
    CONSTRAINT ck_ai_agent_webhook_delivery_detail_payload_size CHECK (
        octet_length(payload_json::text) <= 2097152
    )
);

INSERT INTO ai_agent_webhook_delivery_detail (
    tenant_id,
    organization_id,
    webhook_id,
    delivery_id,
    payload_json,
    created_at,
    updated_at
)
SELECT
    delivery.tenant_id,
    delivery.organization_id,
    delivery.webhook_id,
    delivery.delivery_id,
    delivery.payload_json,
    delivery.created_at,
    delivery.updated_at
FROM ai_agent_webhook_delivery AS delivery
WHERE NOT EXISTS (
    SELECT 1
    FROM ai_agent_webhook_delivery_detail AS detail
    WHERE detail.tenant_id = delivery.tenant_id
      AND detail.organization_id = delivery.organization_id
      AND detail.webhook_id = delivery.webhook_id
      AND detail.delivery_id = delivery.delivery_id
)
ON CONFLICT (tenant_id, organization_id, webhook_id, delivery_id) DO NOTHING;

COMMIT;
