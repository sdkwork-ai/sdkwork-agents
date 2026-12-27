-- sdkwork:migration
-- id: 0043_agents_reference_indexes
-- engine: postgres
-- module: agents
-- purpose: Revert the reference/tenant supporting indexes.
-- reversible: true
-- rollback: down-migration
-- transactional: false
-- lock: share-update-exclusive (DROP INDEX CONCURRENTLY does not block reads/writes)
-- lock_timeout: 5s
-- statement_timeout: 60min

SET lock_timeout = '5s';
SET statement_timeout = '60min';

DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_audit_event_tenant_id_agent_internal_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_project_tenant_id_default_agent_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_session_tenant_id_agent_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_session_tenant_id_organization_id_parent__ff56c93e;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_session_runtime_binding_tenant_id_organiz_08045811;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_turn_tenant_id_agent_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_turn_tenant_id_organization_id_session_id_e6be1bf4;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_turn_input_queue_entry_tenant_id_agent_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_session_item_tenant_id_organization_id_se_16550cad;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_interaction_tenant_id_organization_id_ses_c62bb2c0;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_session_checkpoint_tenant_id_organization_0bfcd653;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_task_tenant_id_agent_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_task_tenant_id_organization_id_session_id_f8b4cbd7;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_task_run_tenant_id_organization_id_sessio_de925496;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_agent_task_run_tenant_id_organization_id_retry_of_run_id;
DROP INDEX CONCURRENTLY IF EXISTS idx_ai_expert_translation_tenant_id_expert_agent_id;
