# REVIEW-20261217: agents list binds one organization scope

- Status: implemented
- Date: `2026-12-17`
- Owner: `agents-platform`
- Scope: `ai_agent` list/count SQL and the in-memory equivalent; the two remaining
  `check-tenant-isolation-sql.mjs` DB091 findings for `SQL_LIST_AGENT` / `SQL_COUNT_AGENT`

## Defect

Both agent list statements used

```sql
AND ($2::bigint IS NULL OR organization_id = $2)
```

so an absent organization parameter widened the listing to every organization of the tenant.
The isolation gate reported DB091 for both. Production HTTP handlers already bound the
resolved scope (`TENANT` → `0`, `ORGANIZATION` → the positive organization id), but the SQL
contract still allowed the widening and the in-memory adapter (`agent_matches_list_query`)
skipped the organization predicate entirely when `organization_id` was `None`.

## Fixed

- `SQL_LIST_AGENT` and `SQL_COUNT_AGENT` now require `organization_id = $2` (no `IS NULL` /
  optional form).
- `SqlAgentRepository::list` and `count_rows` bind the resolved scope unconditionally:
  `query.organization_id.unwrap_or(0)`; an absent organization context is the tenant-level
  sentinel `0`, never "all organizations".
- `agent_matches_list_query` applies the same rule (`record.organization_id ==
  query.organization_id.unwrap_or(0)`), so the in-memory adapter agrees with the SQL adapter.
- Existing fixture records use `organization_id = 0`, so tenant-scoped queries keep the same
  result shape; organization-scoped tests continue to call `for_organization(id)`.

## Verification

| Command | Result |
| --- | --- |
| `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .` | **`tenant isolation SQL standard ok`** (previously 2 DB091 findings) |
| `cargo test -p sdkwork-intelligence-agents-service --lib` | 535 passed, 30 failed; every failure is a Codex-provider bootstrap test that needs the `codex-test` feature (`codex provider is not enabled in this build`). The agent-list tests `agent_list_all_data_view_returns_every_agent_for_both_surfaces`, `in_memory_agent_list_all_data_view_returns_every_agent`, `admin_view_filter_and_consumer_policy_are_independent` and the organization-scoped list tests passed |
| `cargo test -p sdkwork-intelligence-agents-service --lib --features codex-test` | compile failed in the upstream `codex-network-proxy` dependency on Windows (26 platform errors), so the feature-enabled run is not available on this machine |

Without `codex-test`, 30 tests that bootstrap the embedded Codex provider fail with
`codex provider is not enabled in this build`; that is the intended feature gate, not a list
or isolation failure. The feature-enabled run is blocked by a Windows build error in an
upstream dependency and needs a platform supported by that dependency (or a CI Linux runner).
