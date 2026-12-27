-- sdkwork:migration-down
-- id: 0039_audit_event_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the audit event payload detail side table and its supporting
--   scoped uniqueness index. Legacy hot-row payload columns remain dual-written,
--   so rollback loses no audit payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_audit_event_detail;
ALTER TABLE ai_agent_audit_event
    DROP CONSTRAINT IF EXISTS uk_ai_agent_audit_event_scope_id;
DROP INDEX IF EXISTS uk_ai_agent_audit_event_scope_id;

COMMIT;
