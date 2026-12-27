-- sdkwork:migration-down
-- id: 0046_runtime_and_host_capabilities_bounds
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the runtime binding and execution host capabilities byte
--   budget constraints added by 0046.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent_runtime_binding
    DROP CONSTRAINT IF EXISTS ck_ai_agent_runtime_binding_capabilities_size;
ALTER TABLE ai_agent_execution_host
    DROP CONSTRAINT IF EXISTS ck_ai_agent_execution_host_capabilities_bytes;

COMMIT;
