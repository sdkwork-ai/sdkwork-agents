-- sdkwork:migration-down
-- id: 0045_expert_catalog_payload_bounds
-- engine: postgres
-- module: sdkwork-agents
-- reversible: true
-- rollback: down-migration
-- purpose: Drop the expert catalog, tag, category, instructions, and persona
--   UTF-8 byte-budget constraints added by 0045.

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '120s';

ALTER TABLE ai_agent DROP CONSTRAINT IF EXISTS ck_ai_agent_tags_json_size;
ALTER TABLE ai_agent DROP CONSTRAINT IF EXISTS ck_ai_agent_allowed_role_codes_size;
ALTER TABLE ai_agent_category DROP CONSTRAINT IF EXISTS ck_ai_agent_category_tags_json_size;
ALTER TABLE ai_agent_category DROP CONSTRAINT IF EXISTS ck_ai_agent_category_attributes_json_size;
ALTER TABLE ai_expert_team DROP CONSTRAINT IF EXISTS ck_ai_expert_team_tags_json_size;
ALTER TABLE ai_expert_team DROP CONSTRAINT IF EXISTS ck_ai_expert_team_tags_en_json_size;
ALTER TABLE ai_expert_team DROP CONSTRAINT IF EXISTS ck_ai_expert_team_examples_json_size;
ALTER TABLE ai_expert_team DROP CONSTRAINT IF EXISTS ck_ai_expert_team_examples_en_json_size;
ALTER TABLE ai_expert_team_member DROP CONSTRAINT IF EXISTS ck_ai_expert_team_member_instructions_size;
ALTER TABLE ai_expert_persona DROP CONSTRAINT IF EXISTS ck_ai_expert_persona_text_size;

COMMIT;
