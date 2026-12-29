-- sdkwork:migration
-- id: 0048_agent_automation
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Revert 0048_agent_automation.up.sql. Dropping the three automation
--   tables discards cloud automation tasks, runs, and attempts; existing
--   generic agent tasks and sessions remain untouched.
-- reversible: true
-- rollback: forward fix by reapplying 0048_agent_automation.up.sql.
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

DROP TABLE IF EXISTS ai_agent_automation_run_attempt;
DROP TABLE IF EXISTS ai_agent_automation_run;
DROP TABLE IF EXISTS ai_agent_automation_task;

COMMIT;
