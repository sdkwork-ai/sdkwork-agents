# PostgreSQL Migrations

Pre-launch the agents schema is consolidated on the single greenfield baseline:
`database/ddl/baseline/postgres/0001_agents_baseline.sql`. It contains the
complete `7.10.0` schema (canonical Agent, Session, Turn, Task Run/Attempt,
Turn input queue, provider Session directory, typed Interaction envelope,
materialized Session activity keyset (`ai_agent_session.activity_at` with
trigger-maintained recency), turn streaming-content checkpoint, execution
host registry, durable session execution placement, the expert catalog with its
market profiles and curated collections, and
simplified `agent.`/`binding.`/`provider.` identity namespaces).

The ordered catch-up migrations align previously initialized shared
development schemas with the folded baseline; fresh baseline installs no-op
them via `IF NOT EXISTS`:

- `0001` materializes the agent tool configuration and generated media asset
  tables.
- `0002` enforces the `organization_id NOT NULL DEFAULT 0` standard on every
  table.
- `0003` materializes the execution host registry
  (`ai_agent_execution_host`) and the durable session execution placement
  (`ai_agent_session_execution_placement`).
- `0004` adds `ai_agent.allowed_role_codes`, the IAM role-code assignment list
  (`[]` = every role, the default).
- `0005` materializes the managed agent category catalog
  (`ai_agent_category`).
- `0006` materializes the manifest-derived agent delivery projection columns
  (`agent_kind`, `runtime_family`, `category_code`, `distribution_kind`,
  `distribution_json`) on `ai_agent`; the manifest stays the authored
  authority and a re-apply recomputes every value.
- `0007` corrects `runtime_family` so a manifest without a runtime descriptor is
  not labeled `rig`: the family derives from the declared runtime or from the
  `rig-rust` implementation type, and stays NULL otherwise.
- `0008` enforces the delivery invariants: local-execution agents require a
  bounded zip archive (entrypoint plus archive reference or Drive locator) and
  the harness runtime protocol; conversation agents reject an archive.
- `0009` normalizes the built-in chat agent (`agent.chat.default`) to tenant
  visibility: built-in ids are unique per tenant, so a `private` record made the
  shared assistant unreadable for every member but its creator while still
  answering 409 to their create attempts.
- `0010` materializes the expert catalog's team and persona aggregates
  (`ai_expert_team`, `ai_expert_team_member`, `ai_expert_persona`). An expert is
  an ordinary managed agent grouped by an `ai_agent_category` row; the
  migration adds the ordered team membership and the localized persona body that
  agents cannot express. The catalog data is authored in
  `sdkwork-specs/specs/expert-catalog` (see `EXPERTS_CATALOG_SPEC.md`) and seeded
  by `scripts/generate-expert-seeds.mjs`.
- `0011` materializes the expert market's editorial layer
  (`ai_expert_profile`, `ai_expert_collection`, `ai_expert_collection_item`):
  the per-expert usage count, badge, division catalog order and publish time,
  plus the curated featured shelves with ordered bilingual member labels. The
  rows are seeded by the hand-maintained `004_expert_market` seed.
- `0015` turns the expert collection tables into the unified featured-shelf
  model: `kind` (`item` with exactly one member, or `collection` with at least
  one), the shelf artwork reference and visibility policy, and the per-member
  copy override plus "install with the collection" flag.
- `0016` adds `ai_expert_team.allowed_role_codes`, the IAM role-code assignment
  list for an expert team (`[]` = every role, the default), with a JSON-array
  check constraint and a GIN index.
- `0017` covers the expert catalog read path with the two partial expression
  indexes (`idx_ai_agent_expert_catalog_order`, `idx_ai_agent_expert_slug`) that
  restrict the catalog scan to the expert rows and provide the catalog order
  `(display_name, agent_id)`.
- `0018` moves expert-catalog display text into locale translation rows
  (`ai_agent_category_translation`, `ai_expert_translation`) keyed by
  `(resource, locale, field_name)`, and persists the team's catalog division as
  `ai_expert_team.category_code` with a composite foreign key to
  `ai_agent_category`. The base display columns keep the default-locale
  (`zh-CN`) text as the fallback.
- `0019` materializes the expert catalog's manifest projections
  (`ai_agent.expert_slug`, `expert_emoji`, `expert_division_code`) as STORED
  generated columns and adds `idx_ai_agent_expert_slug_gen` plus
  `idx_ai_expert_translation_by_expert` with `INCLUDE (locale, field_name,
  value)`. The catalog page is now selected by SQL (`LIMIT`/`OFFSET`) and
  aggregates one expert's four localized display values in a single index-only
  probe instead of four correlated subqueries per row.
- `0021` adds `ai_expert_team.avatar_uri`, the team's optional avatar locator
  (a `drive://spaces/<space>/nodes/<node>` reference or an `https://` URL,
  length-bounded by a check constraint). NULL is the honest "no uploaded
  avatar" state: clients render a deterministic fallback instead of a stored
  placeholder, so seeded and pre-existing teams converge without a backfill.
- `0022` gives `agent_visibility_policy` an `organization_id` primary-key
  component. `TENANT` sessions use `0`; `ORGANIZATION` sessions use the
  positive organization from their verified access token, so the role
  restriction switch no longer crosses lanes.
- `0023` adds `ai_agent` public-market publication provenance (`public_market_public_id`
  on source experts plus `public_market_source_organization_id` /
  `public_market_source_agent_id` on tenant-global clones) and a partial source
  index so an organization can publish and unpublish its own expert copies.
- `0029` binds `ai_agent_runtime_execution` uniqueness and its list/timeline
  keyset indexes to `organization_id`, matching the server-resolved execution
  scope used by create, retrieve, update, list, and async cursor fingerprints.
- `0030` adds keyset list indexes for scheduled tasks, tool assets, execution
  hosts, and tool configurations, and replaces the tool-asset user index with
  partial scope/user orderings that match the list queries.
- `0031` expands `ai_agent_runtime_execution` with the 1:1 scoped
  `ai_agent_runtime_execution_detail` payload table (cascade delete, 1 MiB
  per-payload checks) and backfills existing execution payloads while keeping
  the legacy hot-row payload columns readable during the compatibility window.
- `0032` expands `ai_agent_turn` with the 1:1 scoped `ai_agent_turn_detail`
  streaming checkpoint table (cascade delete, 4 MiB bound), backfills existing
  streaming checkpoints, and moves streaming reads to the detail row while
  retaining dual-write to the legacy column for rollback.
- `0033` expands `ai_agent_session_item` with the 1:1 scoped
  `ai_agent_session_item_detail` payload table (content, tool arguments/result,
  provider payload; cascade delete; per-column byte bounds), backfills existing
  items, and dual-writes item payload rows through the item insert/update SQL
  while retaining legacy hot-row columns for compatibility.
- `0034` expands `ai_agent_turn_input_queue_entry` with the 1:1 scoped
  `ai_agent_turn_input_queue_entry_detail` payload table (content, attachment
  metadata, Drive refs; cascade delete; byte bounds), backfills existing queue
  entries, and dual-writes queue insert/update SQL while retaining legacy
  hot-row columns for compatibility.
- `0035` expands `ai_agent_interaction` with the 1:1 scoped
  `ai_agent_interaction_detail` payload table (prompt, options array,
  request/resolution objects; cascade delete; byte bounds), backfills existing
  interactions, and dual-writes interaction insert/update SQL while retaining
  legacy hot-row columns for compatibility.
- `0036` expands `ai_agent_task` with the 1:1 scoped `ai_agent_task_detail`
  payload table (prompt, metadata JSON object; cascade delete; byte bounds),
  backfills existing tasks, dual-writes task insert/update SQL, and moves the
  single-record task read to the detail row while retaining legacy columns for
  compatibility.
- `0037` expands `ai_agent_webhook_delivery` with the 1:1 scoped
  `ai_agent_webhook_delivery_detail` payload table (2 MiB event payload;
  cascade delete), backfills existing deliveries, dual-writes delivery insert
  SQL, and moves the single-record delivery read to the detail row while
  retaining the legacy hot-row payload column for compatibility.
- `0038` expands `ai_agent_outbox_event` with the 1:1 scoped
  `ai_agent_outbox_event_detail` payload/headers table (2 MiB payload, 64 KiB
  headers; cascade delete), backfills existing outbox events, and dual-writes
  the transactional outbox insert while retaining legacy hot-row columns for
  compatibility.
- `0039` expands `ai_agent_audit_event` with the 1:1 scoped
  `ai_agent_audit_event_detail` payload table (64 KiB sanitized payload; cascade
  delete), adds the scoped audit event uniqueness index required by the
  composite foreign key, backfills existing audit payloads, and dual-writes the
  audit insert while retaining the legacy hot-row payload column for
  compatibility.
- `0040` expands `ai_agent_tool_configuration` with the 1:1 scoped
  `ai_agent_tool_configuration_detail` default-arguments payload table (256 KiB
  payload; cascade delete), backfills existing configurations, dual-writes the
  tool configuration upsert, and moves the single-record configuration read to
  the detail row while retaining the legacy hot-row column for compatibility.
- `0041` expands `ai_agent_version` with the 1:1 scoped
  `ai_agent_version_detail` manifest/default-intent payload table (1 MiB
  manifest, 256 KiB intent; cascade delete), backfills existing version
  snapshots, dual-writes application and expert-catalog version inserts, and
  moves single-record version reads to the detail row while retaining legacy
  hot-row columns for compatibility.
- `0042` expands `ai_agent_model_configuration_profile` with the 1:1
  owner-scoped `ai_agent_model_configuration_profile_detail`
  configuration/secret-binding payload table (1 MiB / 256 KiB; cascade delete),
  adds the scoped parent uniqueness constraint required by the composite
  foreign key, backfills existing profiles, dual-writes the profile upsert, and
  moves the scoped single-record profile read to the detail row while retaining
  legacy hot-row columns for compatibility.
- `0043` adds leading supporting indexes for reference/foreign-key columns and
  tenant-leading indexes for tenant-scoped tables without one, built with
  `CONCURRENTLY` to avoid blocking reads or writes.
- `0044` enforces UTF-8 byte budgets on the remaining core manifest, default
  intent, webhook event-type, and tool default-argument columns, attaching
  constraints `NOT VALID` and validating them online.
- `0045` enforces UTF-8 byte budgets on expert team/category tags and examples,
  expert persona/instructions text, and agent/category JSON payload columns,
  attaching constraints `NOT VALID` and validating them online.
- `0046` enforces UTF-8 byte budgets on runtime binding and execution host
  capabilities JSONB columns, attaching constraints `NOT VALID` and validating
  them online.

The lifecycle orchestrator applies the baseline once on an empty schema
(`baseline-plus-migrations`, `lifecycle.autoMigrate=false`). The drift gate
then verifies the live schema against `database/contract/`.

After first production release, add ordered expand/contract migrations without
rewriting the released baseline.
