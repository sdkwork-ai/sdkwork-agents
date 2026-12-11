-- sdkwork:migration
-- id: 0020_turn_department_snapshot
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Durable department attribution for usage reporting. `department_id`
--   snapshots the turn owner's primary department (resolved at turn creation
--   through the turn department resolver port; membership stays owned by
--   sdkwork-iam, no cross-module join at read time). Nullable: rows created
--   before this migration, or while no resolver is wired, stay unattributed
--   and are reported under the single `unattributed` group — never backfilled
--   with fabricated attribution.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

ALTER TABLE ai_agent_turn
    ADD COLUMN IF NOT EXISTS department_id TEXT;

CREATE INDEX IF NOT EXISTS idx_ai_agent_turn_department
    ON ai_agent_turn (tenant_id, organization_id, department_id, created_at DESC)
    WHERE department_id IS NOT NULL;

COMMIT;
