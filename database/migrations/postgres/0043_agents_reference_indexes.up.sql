-- sdkwork:migration
-- id: 0043_agents_reference_indexes
-- engine: postgres
-- module: agents
-- purpose: Add leading supporting indexes for reference/foreign-key columns
--   and tenant-leading indexes for tenant-scoped tables without one
--   (DATABASE_SPEC.md sections 10.1 and 10.2, DB180).
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (concurrent builds; does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min
--
-- Run each statement outside a transaction (CREATE INDEX CONCURRENTLY is
-- rejected inside one). An interrupted build may leave an invalid index; drop
-- that exact invalid index and rerun.

SET lock_timeout = '5s';
SET statement_timeout = '60min';

CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_audit_event_tenant_id_agent_internal_id
    ON ai_agent_audit_event (tenant_id, agent_internal_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_project_tenant_id_default_agent_id
    ON ai_agent_project (tenant_id, default_agent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_session_tenant_id_agent_id
    ON ai_agent_session (tenant_id, agent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_session_tenant_id_organization_id_parent__ff56c93e
    ON ai_agent_session (tenant_id, organization_id, parent_session_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_session_runtime_binding_tenant_id_organiz_08045811
    ON ai_agent_session_runtime_binding (tenant_id, organization_id, session_id, owner_user_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_turn_tenant_id_agent_id
    ON ai_agent_turn (tenant_id, agent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_turn_tenant_id_organization_id_session_id_e6be1bf4
    ON ai_agent_turn (tenant_id, organization_id, session_id, runtime_binding_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_turn_input_queue_entry_tenant_id_agent_id
    ON ai_agent_turn_input_queue_entry (tenant_id, agent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_session_item_tenant_id_organization_id_se_16550cad
    ON ai_agent_session_item (tenant_id, organization_id, session_id, parent_item_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_interaction_tenant_id_organization_id_ses_c62bb2c0
    ON ai_agent_interaction (tenant_id, organization_id, session_id, turn_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_session_checkpoint_tenant_id_organization_0bfcd653
    ON ai_agent_session_checkpoint (tenant_id, organization_id, session_id, turn_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_task_tenant_id_agent_id
    ON ai_agent_task (tenant_id, agent_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_task_tenant_id_organization_id_session_id_f8b4cbd7
    ON ai_agent_task (tenant_id, organization_id, session_id, agent_id, owner_user_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_task_run_tenant_id_organization_id_sessio_de925496
    ON ai_agent_task_run (tenant_id, organization_id, session_id, agent_id, owner_user_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_agent_task_run_tenant_id_organization_id_retry_of_run_id
    ON ai_agent_task_run (tenant_id, organization_id, retry_of_run_id);
CREATE INDEX CONCURRENTLY IF NOT EXISTS idx_ai_expert_translation_tenant_id_expert_agent_id
    ON ai_expert_translation (tenant_id, expert_agent_id);
