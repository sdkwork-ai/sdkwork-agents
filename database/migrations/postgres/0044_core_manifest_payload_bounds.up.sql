-- sdkwork:migration
-- id: 0044_core_manifest_payload_bounds
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Declare and enforce hard UTF-8 byte budgets on the remaining
--   unbounded core manifest, intent, webhook event-type, and tool default
--   argument payload columns. Constraints attach NOT VALID and then validate
--   online so existing rows are checked without long write blocking.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: brief ACCESS EXCLUSIVE to attach constraints, SHARE UPDATE EXCLUSIVE to validate
-- lock_timeout: 5s
-- statement_timeout: 180s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '180s';

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('ai_agent', 'ck_ai_agent_manifest_json_size', 'octet_length(manifest_json::text) <= 1048576'),
            ('ai_agent', 'ck_ai_agent_default_intent_json_size', 'default_code_task_intent_json IS NULL OR octet_length(default_code_task_intent_json::text) <= 262144'),
            ('ai_agent_version', 'ck_ai_agent_version_manifest_size', 'octet_length(manifest_json::text) <= 1048576'),
            ('ai_agent_version', 'ck_ai_agent_version_default_intent_size', 'default_code_task_intent_json IS NULL OR octet_length(default_code_task_intent_json::text) <= 262144'),
            ('ai_agent_webhook_subscription', 'ck_ai_agent_webhook_subscription_event_types_size', 'octet_length(event_types_json::text) <= 65536'),
            ('ai_agent_tool_configuration', 'ck_ai_agent_tool_configuration_default_arguments_size', 'octet_length(default_arguments_json) <= 262144')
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
            ('ai_agent', 'ck_ai_agent_manifest_json_size'),
            ('ai_agent', 'ck_ai_agent_default_intent_json_size'),
            ('ai_agent_version', 'ck_ai_agent_version_manifest_size'),
            ('ai_agent_version', 'ck_ai_agent_version_default_intent_size'),
            ('ai_agent_webhook_subscription', 'ck_ai_agent_webhook_subscription_event_types_size'),
            ('ai_agent_tool_configuration', 'ck_ai_agent_tool_configuration_default_arguments_size')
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
