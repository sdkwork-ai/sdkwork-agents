-- sdkwork:migration
-- id: 0046_runtime_and_host_capabilities_bounds
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Declare and enforce UTF-8 byte budgets on the remaining runtime
--   binding and execution host capabilities JSONB payloads. Constraints attach
--   NOT VALID and validate online.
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
            ('ai_agent_runtime_binding', 'ck_ai_agent_runtime_binding_capabilities_size', 'octet_length(capabilities_json::text) <= 65536'),
            ('ai_agent_execution_host', 'ck_ai_agent_execution_host_capabilities_bytes', 'octet_length(capabilities_json::text) <= 65536')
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
            ('ai_agent_runtime_binding', 'ck_ai_agent_runtime_binding_capabilities_size'),
            ('ai_agent_execution_host', 'ck_ai_agent_execution_host_capabilities_bytes')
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
