# Database Contract State

Status: active pre-launch baseline consolidation

Updated: 2026-11-28

## Current Contract

- Contract version: `7.10.0`
- Managed engine: PostgreSQL
- Physical authority: `database/ddl/baseline/postgres/0001_agents_baseline.sql`
- Lifecycle strategy: `baseline-plus-migrations`
- Development migrations: catch-up set `0001`..`0019` aligning
  previously initialized shared development schemas with the folded baseline
- Active tables: 42

The full current schema is installed from one baseline on an empty schema and
tracked in `ops_database_installation_state`. The original pre-launch forward
development migrations (`0001`..`0007`) were removed when the baseline was
folded to the complete schema; the restored catch-up migrations
(`0001` tool configuration/asset tables, `0002` `organization_id`
standardization, `0003` execution host registry and session execution
placement, `0004` agent role assignment, `0005` managed agent category
catalog, `0006` manifest-derived agent kind/runtime/category/distribution
projection columns, `0007` honest runtime-family projection, `0008` delivery
invariant constraints, `0009` built-in chat agent tenant visibility, `0010`
  expert team and persona aggregates, `0011` expert market profiles and
  collections, `0012` agent category taxonomy, `0013` expert team coordinator
  prompt and the summonable constraints bound, `0015` expert collection kind and
  the unified featured-shelf presentation columns, `0016` expert team role
  assignment, `0017` expert catalog read-path indexes, `0018` expert catalog
  translation tables and the team category association, `0019` expert catalog
  generated manifest projections and the per-expert translation index) re-align
  databases that were initialized from an older baseline and no-op on fresh
  baseline installs via `IF NOT EXISTS`. There is
no dual-write path, derived read store, legacy Session table, or runtime
compatibility branch.

After first production release, add ordered expand/contract migrations without
rewriting the released baseline.

## Operational Checks

```powershell
pnpm db:validate
pnpm db:plan
pnpm db:drift:check
```
