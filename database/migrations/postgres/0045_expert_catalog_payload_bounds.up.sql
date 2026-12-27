-- sdkwork:migration
-- id: 0045_expert_catalog_payload_bounds
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Declare and enforce UTF-8 byte budgets on the remaining expert
--   catalog, agent/category tags, and persona/instructions content columns.
--   Constraints attach NOT VALID and then validate online.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: brief ACCESS EXCLUSIVE to attach constraints, SHARE UPDATE EXCLUSIVE to validate
-- lock_timeout: 5s
-- statement_timeout: 180s

BEGIN;

SET LOCAL lock_timeout = '5s';
SET LOCAL statement_timeout = '180s';

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('ai_agent', 'ck_ai_agent_tags_json_size', 'octet_length(tags_json::text) <= 16384'),
            ('ai_agent', 'ck_ai_agent_allowed_role_codes_size', 'octet_length(allowed_role_codes::text) <= 16384'),
            ('ai_agent_category', 'ck_ai_agent_category_tags_json_size', 'octet_length(tags_json::text) <= 16384'),
            ('ai_agent_category', 'ck_ai_agent_category_attributes_json_size', 'octet_length(attributes_json::text) <= 65536'),
            ('ai_expert_team', 'ck_ai_expert_team_tags_json_size', 'octet_length(tags_json::text) <= 16384'),
            ('ai_expert_team', 'ck_ai_expert_team_tags_en_json_size', 'octet_length(tags_en_json::text) <= 16384'),
            ('ai_expert_team', 'ck_ai_expert_team_examples_json_size', 'octet_length(examples_json::text) <= 65536'),
            ('ai_expert_team', 'ck_ai_expert_team_examples_en_json_size', 'octet_length(examples_en_json::text) <= 65536'),
            ('ai_expert_team_member', 'ck_ai_expert_team_member_instructions_size', 'octet_length(instructions) <= 65536 AND octet_length(instructions_en) <= 65536'),
            ('ai_expert_persona', 'ck_ai_expert_persona_text_size', 'octet_length(persona_text) <= 262144')
        ) AS constraints(tbl, cname, expr)
    LOOP
        IF NOT EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I ADD CONSTRAINT %I CHECK (%s) NOT VALID',
                item.tbl,
                item.cname,
                item.expr
            );
        END IF;
    END LOOP;
END
$$;

DO $$
DECLARE
    item record;
BEGIN
    FOR item IN
        SELECT *
        FROM (VALUES
            ('ai_agent', 'ck_ai_agent_tags_json_size'),
            ('ai_agent', 'ck_ai_agent_allowed_role_codes_size'),
            ('ai_agent_category', 'ck_ai_agent_category_tags_json_size'),
            ('ai_agent_category', 'ck_ai_agent_category_attributes_json_size'),
            ('ai_expert_team', 'ck_ai_expert_team_tags_json_size'),
            ('ai_expert_team', 'ck_ai_expert_team_tags_en_json_size'),
            ('ai_expert_team', 'ck_ai_expert_team_examples_json_size'),
            ('ai_expert_team', 'ck_ai_expert_team_examples_en_json_size'),
            ('ai_expert_team_member', 'ck_ai_expert_team_member_instructions_size'),
            ('ai_expert_persona', 'ck_ai_expert_persona_text_size')
        ) AS constraints(tbl, cname)
    LOOP
        IF EXISTS (
            SELECT 1
            FROM pg_constraint
            WHERE conname = item.cname
              AND conrelid = to_regclass(format('%I', item.tbl))
              AND NOT convalidated
        ) THEN
            EXECUTE format(
                'ALTER TABLE %I VALIDATE CONSTRAINT %I',
                item.tbl,
                item.cname
            );
        END IF;
    END LOOP;
END
$$;

COMMIT;
