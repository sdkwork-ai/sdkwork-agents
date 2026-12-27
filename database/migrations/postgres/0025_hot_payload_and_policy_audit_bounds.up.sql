-- sdkwork:migration
-- id: 0025_hot_payload_and_policy_audit_bounds
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Bound the remaining high-volume outbox, webhook-delivery, queued
--   turn input, and model-configuration payload columns, and add created_at to
--   agent_visibility_policy so the policy row carries the standard audit
--   timestamps. Constraints attach NOT VALID and validate online.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: brief ACCESS EXCLUSIVE to attach constraints/column, SHARE UPDATE EXCLUSIVE to validate
-- lock_timeout: 5s
-- statement_timeout: 120s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE agent_visibility_policy
    ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP;

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('ai_agent_outbox_event', 'ck_ai_agent_outbox_event_payload_size', 'octet_length(payload_json::text) <= 2097152'),
            ('ai_agent_outbox_event', 'ck_ai_agent_outbox_event_headers_size', 'octet_length(headers_json::text) <= 65536'),
            ('ai_agent_webhook_delivery', 'ck_ai_agent_webhook_delivery_payload_size', 'octet_length(payload_json::text) <= 2097152'),
            ('ai_agent_turn_input_queue_entry', 'ck_ai_agent_turn_input_queue_entry_attachments_size', 'octet_length(attachment_names_json::text) <= 65536'),
            ('ai_agent_turn_input_queue_entry', 'ck_ai_agent_turn_input_queue_entry_drive_refs_size', 'octet_length(drive_refs_json::text) <= 65536'),
            ('ai_agent_model_configuration_profile', 'ck_ai_agent_model_configuration_profile_configuration_size', 'octet_length(configuration_json) <= 1048576'),
            ('ai_agent_model_configuration_profile', 'ck_ai_agent_model_configuration_profile_secret_bindings_size', 'octet_length(secret_bindings_json) <= 262144')
        ) AS constraints(tbl, cname, expr)
    LOOP
        IF NOT EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I ADD CONSTRAINT %I CHECK (%s) NOT VALID',
                item.tbl,
                item.cname,
                item.expr
            );
        END IF;
    END LOOP;
END
$$;

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('ai_agent_outbox_event', 'ck_ai_agent_outbox_event_payload_size'),
            ('ai_agent_outbox_event', 'ck_ai_agent_outbox_event_headers_size'),
            ('ai_agent_webhook_delivery', 'ck_ai_agent_webhook_delivery_payload_size'),
            ('ai_agent_turn_input_queue_entry', 'ck_ai_agent_turn_input_queue_entry_attachments_size'),
            ('ai_agent_turn_input_queue_entry', 'ck_ai_agent_turn_input_queue_entry_drive_refs_size'),
            ('ai_agent_model_configuration_profile', 'ck_ai_agent_model_configuration_profile_configuration_size'),
            ('ai_agent_model_configuration_profile', 'ck_ai_agent_model_configuration_profile_secret_bindings_size')
        ) AS constraints(tbl, cname)
    LOOP
        IF EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
              AND NOT convalidated
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I VALIDATE CONSTRAINT %I',
                item.tbl,
                item.cname
            );
        END IF;
    END LOOP;
END
$$;

COMMIT;
