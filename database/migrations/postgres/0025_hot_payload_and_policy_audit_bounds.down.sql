-- sdkwork:migration-down
-- id: 0025_hot_payload_and_policy_audit_bounds
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Remove the hot payload bounds and agent_visibility_policy.created_at
--   column added by 0025.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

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
        EXECUTE format(
            'ALTER TABLE IF EXISTS %I DROP CONSTRAINT IF EXISTS %I',
            item.tbl,
            item.cname
        );
    END LOOP;
END
$$;

ALTER TABLE agent_visibility_policy
    DROP COLUMN IF EXISTS created_at;

COMMIT;
