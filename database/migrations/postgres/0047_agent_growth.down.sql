-- sdkwork:migration
-- id: 0047_agent_growth
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Revert the per-agent growth state table created by
--   0047_agent_growth.up.sql. Dropping the table discards pet-raising growth
--   progress only; managed agent records are untouched.
-- reversible: true
-- rollback: forward-fix
-- transactional: true

BEGIN;

DROP TABLE IF EXISTS ai_agent_growth_state;

COMMIT;
