-- sdkwork:migration
-- id: 0018_expert_catalog_translation
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Store expert-catalog display text as locale translation rows and
--   persist an expert team's catalog division.
--
--   The catalog is authored in Chinese and English. Before this migration the
--   generated locale seeds rewrote the single-valued `ai_agent.display_name`,
--   `ai_agent.description` and `ai_agent_category.name` columns, so whichever
--   locale ran last owned the catalog display and a client could never render
--   the other language. The display text now lives in translation rows keyed by
--   `(resource, locale, field_name)` per DATABASE_SPEC 6.4.1; the base columns
--   keep the default-locale (`zh-CN`) display as the fallback.
--
--   `ai_expert_team` also gains `category_code`, the composite foreign key to
--   `ai_agent_category`: a team's catalog division becomes a persisted
--   association instead of a property inferred from its members. The backfill
--   only assigns the division when every member already agrees on one, so a
--   mixed team keeps a null category until the catalog seed writes its authored
--   division.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: lightweight
-- lock_timeout: 2s
-- statement_timeout: 30s

BEGIN;

CREATE TABLE IF NOT EXISTS ai_agent_category_translation (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL DEFAULT 0,
    organization_id BIGINT NOT NULL DEFAULT 0,
    category_code VARCHAR(128) NOT NULL,
    locale VARCHAR(16) NOT NULL,
    field_name VARCHAR(32) NOT NULL,
    value TEXT NOT NULL,
    version BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    CONSTRAINT uk_ai_agent_category_translation_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_agent_category_translation_field UNIQUE (
        tenant_id, organization_id, category_code, locale, field_name
    ),
    CONSTRAINT ck_ai_agent_category_translation_locale CHECK (
        locale ~ '^[a-z]{2}(-[A-Z]{2})?$'
    ),
    CONSTRAINT ck_ai_agent_category_translation_field CHECK (
        field_name IN ('name', 'description')
    ),
    CONSTRAINT ck_ai_agent_category_translation_value CHECK (
        char_length(BTRIM(value)) > 0 AND char_length(value) <= 4000
    ),
    CONSTRAINT ck_ai_agent_category_translation_version CHECK (version >= 0),
    CONSTRAINT fk_ai_agent_category_translation_category FOREIGN KEY (
        tenant_id, organization_id, category_code
    ) REFERENCES ai_agent_category (
        tenant_id, organization_id, category_code
    )
);

CREATE INDEX IF NOT EXISTS idx_ai_agent_category_translation_lookup
    ON ai_agent_category_translation (
        tenant_id, organization_id, locale, category_code, field_name
    );

CREATE TABLE IF NOT EXISTS ai_expert_translation (
    id BIGINT NOT NULL PRIMARY KEY,
    uuid VARCHAR(96) NOT NULL,
    tenant_id BIGINT NOT NULL DEFAULT 0,
    organization_id BIGINT NOT NULL DEFAULT 0,
    expert_agent_id VARCHAR(128) NOT NULL,
    locale VARCHAR(16) NOT NULL,
    field_name VARCHAR(32) NOT NULL,
    value TEXT NOT NULL,
    version BIGINT NOT NULL DEFAULT 0,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    CONSTRAINT uk_ai_expert_translation_uuid UNIQUE (uuid),
    CONSTRAINT uk_ai_expert_translation_field UNIQUE (
        tenant_id, organization_id, expert_agent_id, locale, field_name
    ),
    CONSTRAINT ck_ai_expert_translation_expert_id CHECK (
        expert_agent_id ~ '^agent\.expert\.[a-z0-9][a-z0-9.-]{0,120}$'
    ),
    CONSTRAINT ck_ai_expert_translation_locale CHECK (
        locale ~ '^[a-z]{2}(-[A-Z]{2})?$'
    ),
    CONSTRAINT ck_ai_expert_translation_field CHECK (
        field_name IN ('name', 'description')
    ),
    CONSTRAINT ck_ai_expert_translation_value CHECK (
        char_length(BTRIM(value)) > 0 AND char_length(value) <= 4000
    ),
    CONSTRAINT ck_ai_expert_translation_version CHECK (version >= 0),
    CONSTRAINT fk_ai_expert_translation_agent FOREIGN KEY (
        tenant_id, expert_agent_id
    ) REFERENCES ai_agent (
        tenant_id, agent_id
    )
);

CREATE INDEX IF NOT EXISTS idx_ai_expert_translation_lookup
    ON ai_expert_translation (
        tenant_id, organization_id, locale, expert_agent_id, field_name
    );

ALTER TABLE ai_expert_team
    ADD COLUMN IF NOT EXISTS category_code VARCHAR(128);

DO $$
BEGIN
    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'ck_ai_expert_team_category_code'
          AND conrelid = 'ai_expert_team'::regclass
    ) THEN
        ALTER TABLE ai_expert_team
            ADD CONSTRAINT ck_ai_expert_team_category_code
            CHECK (
                category_code IS NULL
                OR category_code ~ '^[a-z0-9][a-z0-9_-]{1,127}$'
            );
    END IF;

    IF NOT EXISTS (
        SELECT 1
        FROM pg_constraint
        WHERE conname = 'fk_ai_expert_team_category'
          AND conrelid = 'ai_expert_team'::regclass
    ) THEN
        ALTER TABLE ai_expert_team
            ADD CONSTRAINT fk_ai_expert_team_category FOREIGN KEY (
                tenant_id, organization_id, category_code
            ) REFERENCES ai_agent_category (
                tenant_id, organization_id, category_code
            );
    END IF;
END
$$;

CREATE INDEX IF NOT EXISTS idx_ai_expert_team_tenant_org_category
    ON ai_expert_team (
        tenant_id, organization_id, category_code, status, sort_order, id
    )
    WHERE deleted_at IS NULL;

-- Existing teams converge without a seed run when every member already agrees
-- on one expert category. Mixed teams stay null until the catalog seed writes
-- the authored division.
UPDATE ai_expert_team AS team
SET category_code = inferred.category_code
FROM (
    SELECT member.tenant_id,
           member.organization_id,
           member.team_id,
           MIN(agent.category_code) AS category_code
    FROM ai_expert_team_member AS member
    JOIN ai_agent AS agent
      ON agent.tenant_id = member.tenant_id
     AND agent.organization_id = member.organization_id
     AND agent.agent_id = member.expert_agent_id
    WHERE member.deleted_at IS NULL
      AND agent.deleted_at IS NULL
      AND agent.category_code IS NOT NULL
    GROUP BY member.tenant_id, member.organization_id, member.team_id
    HAVING COUNT(DISTINCT agent.category_code) = 1
) AS inferred
WHERE team.tenant_id = inferred.tenant_id
  AND team.organization_id = inferred.organization_id
  AND team.team_id = inferred.team_id
  AND team.category_code IS NULL
  AND team.deleted_at IS NULL;

COMMIT;
