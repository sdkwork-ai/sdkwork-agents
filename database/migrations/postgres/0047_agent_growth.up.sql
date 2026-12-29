-- sdkwork:migration
-- id: 0047_agent_growth
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Add per-agent growth (pet-raising) state owned by sdkwork-agents
--   (`ai_agent_growth_state`). Identity is
--   (tenant_id, organization_id, agent_id); hardware/device ids are never
--   stored. One managed agent may be an electronic pet, a simulated character,
--   an assistant, or a hardware-bound agent, and every consumer (AIoT, pet
--   apps, chat consoles) reads and evolves the same agent-scoped row through
--   the Agents API.
-- reversible: true
-- rollback: down-migration drops the growth table; agent records are untouched.
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS ai_agent_growth_state (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL,
    organization_id BIGINT NOT NULL DEFAULT 0,
    agent_id VARCHAR(128) NOT NULL,
    stage VARCHAR(32) NOT NULL DEFAULT 'egg',
    level INTEGER NOT NULL DEFAULT 1,
    experience_points BIGINT NOT NULL DEFAULT 0,
    satiety INTEGER NOT NULL DEFAULT 70,
    energy INTEGER NOT NULL DEFAULT 80,
    mood INTEGER NOT NULL DEFAULT 70,
    hygiene INTEGER NOT NULL DEFAULT 75,
    health INTEGER NOT NULL DEFAULT 90,
    affection INTEGER NOT NULL DEFAULT 20,
    traits_json JSONB NOT NULL DEFAULT '[]'::jsonb,
    last_interaction_at TIMESTAMPTZ,
    evolved_at TIMESTAMPTZ,
    version BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    CONSTRAINT uk_ai_agent_growth_state_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_agent_growth_state_scope UNIQUE (
        tenant_id, organization_id, agent_id
    ),
    CONSTRAINT ck_ai_agent_growth_state_agent_id CHECK (
        char_length(BTRIM(agent_id)) > 0 AND char_length(agent_id) <= 128
    ),
    CONSTRAINT ck_ai_agent_growth_state_stage CHECK (
        stage IN ('egg', 'hatchling', 'juvenile', 'adult', 'elder')
    ),
    CONSTRAINT ck_ai_agent_growth_state_level CHECK (
        level >= 1 AND level <= 999
    ),
    CONSTRAINT ck_ai_agent_growth_state_experience CHECK (
        experience_points >= 0 AND experience_points <= 1000000000
    ),
    CONSTRAINT ck_ai_agent_growth_state_stats CHECK (
        satiety BETWEEN 0 AND 100
        AND energy BETWEEN 0 AND 100
        AND mood BETWEEN 0 AND 100
        AND hygiene BETWEEN 0 AND 100
        AND health BETWEEN 0 AND 100
        AND affection BETWEEN 0 AND 100
    ),
    CONSTRAINT ck_ai_agent_growth_state_traits CHECK (
        jsonb_typeof(traits_json) = 'array'
        AND jsonb_array_length(traits_json) <= 32
    ),
    CONSTRAINT ck_ai_agent_growth_state_version CHECK (version >= 0)
);

COMMIT;
