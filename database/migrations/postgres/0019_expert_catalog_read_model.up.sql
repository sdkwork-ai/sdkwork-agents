-- sdkwork:migration
-- id: 0019_expert_catalog_read_model
-- engine: postgres
-- module: sdkwork-agents
-- purpose: Materialize the expert catalog's manifest projections and cover the
--   per-page translation read. `EXPERT_LIST_SQL` used to return the whole
--   tenant catalog (331 rows in the reference tenant), detoast three
--   `manifest_json` fields per row, and run four correlated scalar subqueries
--   into `ai_expert_translation` (1,324 index probes) because every page was
--   selected and sliced in the service. The generated columns below make the
--   catalog slug, emoji and division indexable, and the translation index turns
--   the per-row aggregate of one page into one index-only probe per agent.
--   Measured on PostgreSQL 16.4 / tenant 100001: catalog list 17.735 ms with
--   5,114 shared buffers before; a 20-row deferred page 0.151-0.173 ms and the
--   whole-catalog fill 2.952 ms after.
--
--   `ADD COLUMN ... STORED` evaluates the expression and rewrites `ai_agent`
--   under ACCESS EXCLUSIVE. That is safe at the current catalog size (402
--   `ai_agent` rows in the reference tenant, the whole table is one tenant's
--   managed agents) and must be revisited as an expand/contract pair only if a
--   deployment carries a materially larger agent table.
-- reversible: true
-- rollback: down-migration
-- transactional: true
-- lock: exclusive
-- lock_timeout: 2s
-- statement_timeout: 60s

BEGIN;

ALTER TABLE ai_agent
    ADD COLUMN IF NOT EXISTS expert_slug VARCHAR(128)
        GENERATED ALWAYS AS (NULLIF(BTRIM(manifest_json #>> '{expert,slug}'), '')) STORED,
    ADD COLUMN IF NOT EXISTS expert_emoji VARCHAR(32)
        GENERATED ALWAYS AS (NULLIF(BTRIM(manifest_json #>> '{expert,emoji}'), '')) STORED,
    ADD COLUMN IF NOT EXISTS expert_division_code VARCHAR(128)
        GENERATED ALWAYS AS (NULLIF(BTRIM(manifest_json #>> '{expert,division_code}'), '')) STORED;

-- `EXPERT_PAGE_SQL`: one page of the expert rows plus its exact total. The
-- predicate matches `idx_ai_agent_expert_catalog_order` so the page is an
-- ordered partial-index scan before any translation row is read.
CREATE INDEX IF NOT EXISTS idx_ai_agent_expert_slug_gen
    ON ai_agent (tenant_id, organization_id, expert_slug)
    WHERE deleted_at IS NULL
      AND status = 1
      AND manifest_json->>'domain' = 'experts';

-- `EXPERT_PAGE_SQL` / `EXPERT_DETAIL_SQL`: one aggregated probe per expert row
-- over the four localized display values (name/description x zh-CN/en-US).
-- INCLUDE keeps the aggregate index-only.
CREATE INDEX IF NOT EXISTS idx_ai_expert_translation_by_expert
    ON ai_expert_translation (tenant_id, organization_id, expert_agent_id)
    INCLUDE (locale, field_name, value);

COMMIT;
