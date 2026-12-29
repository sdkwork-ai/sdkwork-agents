# Agents Database Module

Owner: `agents-platform`

Canonical contract: `database/contract/schema.yaml` (`7.11.0`)

Physical authority: `database/ddl/baseline/postgres/0001_agents_baseline.sql`

## Scope

This module is the single system of record for managed agents and durable agent
execution:

```text
AgentWorkspace -> AgentProject -> AgentSession -> AgentTurn -> AgentSessionItem -> AgentInteraction
                                      ^
AgentTask -> AgentTaskRun -> AgentTaskRunAttempt
```

The Session aggregate also owns one current runtime binding, one current
execution placement (requested/effective execution target, pinned execution
host, placement lifecycle and lease evidence), the execution host registry
(docker, micro VM, bare metal, kernel cloud-sandbox pools), resumable
checkpoint references, typed Drive relations, durable Turn input queues,
Task/Run/Attempt scheduling state, retry/lease/fencing state, audit facts, and
transactional outbox facts. External outbox delivery is owned by the platform's
approved generic publisher SPI and is not part of this module; the module hosts
no local Kafka producer, raw HTTP relay, or downstream table writer. IM
conversations, IM delivery state,
runtime-location details, provider catalogs, capability content, and Drive bytes
remain owned by their respective modules.

The module also persists the SDKWork expert catalog: each expert is an
ordinary managed agent (`ai_agent`) grouped by an expert category
(`ai_agent_category`), and the expert aggregates carry what an agent cannot:
`ai_expert_team` (a named team with both display locales and a coordinator
template), `ai_expert_team_member` (ordered, localized duties and instructions),
`ai_expert_persona` (the localized persona body with its content hash),
`ai_expert_profile` (the editorial usage count, badge, catalog order and publish
time), and `ai_expert_collection` / `ai_expert_collection_item` (the market's
curated shelves with ordered, bilingual member labels). The catalog is authored
in `sdkwork-specs/specs/expert-catalog` and rendered into the
`003_expert_catalog` / `002_expert_catalog` seeds by
`scripts/generate-expert-seeds.mjs`; the editorial market layer is seeded by the
hand-maintained `004_expert_market` seed. See
`sdkwork-specs/EXPERTS_CATALOG_SPEC.md`.

Catalog display text is localized through translation rows, not per-language
columns: `ai_agent_category_translation` and `ai_expert_translation` hold one
`(resource, locale, field_name)` row per display field per `DATABASE_SPEC` 6.4.1.
The base `ai_agent_category.name` and `ai_agent.display_name`/`description`
columns keep the default-locale (`zh-CN`) display as the fallback, so locale
seeds can run in any order and still converge on the same bilingual catalog.
`ai_expert_team.category_code` persists the team's catalog division with a
composite foreign key to `ai_agent_category`, so a team is classified by its
authored division rather than by a member intersection.

## Engine And Lifecycle

PostgreSQL is the only managed-store engine. The `7.11.0` greenfield baseline
contains the complete 57-table Session execution, Task scheduling,
execution-placement, expert catalog, and per-agent growth model. It is the only database state
supported before the first release. `baseline-plus-migrations` remains the
lifecycle strategy. New installations use the complete baseline; the
post-baseline migration set brings already-initialized shared development
schemas up to the folded baseline (`0001` tool configuration/asset tables,
`0002` `organization_id` standardization, `0003` execution host registry and
session execution placement, `0004` agent role assignment, `0005` managed agent
category catalog, `0006`-`0008` manifest-derived delivery projections and
invariants, `0009` built-in chat agent tenant visibility, `0010` expert team and
 persona aggregates, `0011` expert market profiles and collections, `0012`
 agent category taxonomy, `0013` expert team coordinator prompt constraints,
 `0014`/`0022` organization-scoped visibility policy, `0015` expert collection
 kind and the unified featured-shelf presentation columns, `0016` expert team
 role assignment, `0017` expert catalog read-path indexes, `0018` expert catalog
 translation tables and the team category association, `0019` expert catalog
 generated manifest projections and the per-expert translation index, `0020`
 durable turn department snapshot, `0021` expert team avatar URI, `0023`
 public-market publication provenance, `0024` chat payload byte bounds, `0025`
 remaining hot payload bounds and policy audit timestamp, `0026` audit
 timestamp completion, `0027` model configuration profile timestamp
 standardization, `0028` chat list keyset indexes, `0029` runtime execution
 organization-scoped identity and list indexes, `0030` agent list keyset
 indexes, `0031` runtime execution payload detail expand and backfill),
 so shared
development schemas converge on the baseline without replaying from an empty
schema.

Lifecycle `init` atomically materializes the consolidated baseline only when the
completion anchor is absent. Automatic pending-migration execution defaults to
disabled (`lifecycle.autoMigrate=false`); release and operator workflows run
`pnpm db:migrate` explicitly before service readiness. An existing partial
schema that already contains the completion anchor is never treated as an empty
database: startup drift validation fails closed instead of replaying the
greenfield baseline.

All business `id` columns are application-allocated signed 64-bit values.
PostgreSQL sequences and identity columns are not used for business IDs.

## Role assignment

`ai_agent.allowed_role_codes` is a JSONB array of IAM role codes allowed to see
and run the agent. An empty array is the default and means every role. Role
codes follow `^[a-z][a-z0-9_.-]{0,127}$`, are validated by the application, and
are indexed with GIN for role-membership filtering.

## Initialization state

This module is in **initialization state** for greenfield deployments:

1. **Baseline** — `database/ddl/baseline/{engine}/0001_agents_baseline.sql` contains the full DDL snapshot.
2. **Migrations** — `database/migrations/{engine}/` carries the documented ordered catch-up set so shared development schemas converge on the folded baseline; fresh baseline installs no-op them through `IF NOT EXISTS`.
3. **Drift** — run `pnpm db:drift:check` before release.


## Initialization and release sync

A database is created and filled by two steps, and the same two steps upgrade an
existing one:

1. **Provision** — `pnpm run db:postgres:init` creates the role, the database
   and the schema from the unified `config/host/postgres.env` profile. A
   deployment that already owns its database skips this step.
2. **Initialize** — `pnpm run db:init` materializes the baseline, applies every
   pending migration and seeds the catalog for **every locale the seed manifest
   declares** (`zh-CN` and `en-US` today). `pnpm run db:bootstrap` is the same
   run without the baseline step, for a database that already exists.

Release synchronization reuses step 2: `pnpm run db:bootstrap` applies new
migrations and re-applies any seed whose content changed, because a seed's
identity includes its content checksum. Unchanged seeds are skipped, so a
release run over an already current database reports `0 seed script(s)`.
`--locale <tag>` narrows a seed run to one locale when that is all a deployment
serves.

Migration and seed checksums are computed over line-ending-normalized content,
and a history row written before that normalization (raw CRLF hash) is still
accepted while the file's content matches. This keeps a Windows checkout
(`core.autocrlf`) and the LF content CI applies on one identity instead of
failing the upgrade with a false `checksum_mismatch`.

## Verification

`database/verification/*.sql` holds the live post-seed contracts. A script that asserts a composed deployment (the agent catalog binds knowledge and memory spaces owned by those modules) is only meaningful where those modules are seeded into the same schema; the expert catalog contract is standalone.
`pnpm run db:verify` runs every script in it against the configured database;
`pnpm run db:verify:catalog` runs only the expert catalog check. The expert
catalog contract asserts:

- 410 expert agents and 410 versions, grouped into 24 expert categories;
- 48 category translation rows and 1,640 expert translation rows (`name` and
  `description` for both catalog locales);
- 59 expert teams with 278 ordered members, each member resolving to a seeded
  expert, every team carrying its authored `category_code`, and all 24 divisions
  covered by at least one team;
- 820 persona rows (410 per locale, `zh-CN` and `en-US`);
- 410 editorial market profiles, 43 curated collections and 129 collection items,
  each item resolving to a seeded expert and its own shelf.

The catalog query plan is reviewed against the seeded size: the expert list
reads `ai_agent` by tenant, organization, status and the manifest's expert
domain, the profile join uses `uk_ai_expert_profile_expert`, and team, member,
persona, collection and collection-item reads each use the composite index that
  matches their filter and order columns. At the current 410-expert size the
planner chooses a sequential scan over `ai_agent`, so no speculative index is
added; the existing tenant/status and category indexes already serve the
filtered reads as the table grows.

## Commands

```bash
pnpm run db:validate
pnpm run db:materialize:contract
pnpm run db:plan
pnpm run db:init
pnpm run db:migrate
pnpm run db:seed
pnpm run db:status
pnpm run db:drift:check
```
