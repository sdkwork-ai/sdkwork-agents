-- sdkwork:migration-down
-- id: 0042_model_configuration_profile_detail
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the model configuration profile payload detail side table and
--   its supporting scoped uniqueness constraint. Legacy hot-row columns remain
--   dual-written, so rollback loses no profile payload data.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

DROP TABLE IF EXISTS ai_agent_model_configuration_profile_detail;
ALTER TABLE ai_agent_model_configuration_profile
    DROP CONSTRAINT IF EXISTS uk_ai_agent_model_configuration_profile_scope_id;

COMMIT;
