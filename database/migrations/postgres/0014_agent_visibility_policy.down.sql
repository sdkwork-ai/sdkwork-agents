-- sdkwork:migration
-- id: 0014_agent_visibility_policy
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Keep the tenant policy on reversal.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

-- Intentionally no-op: the policy switch is retained.
SELECT 1;

COMMIT;
