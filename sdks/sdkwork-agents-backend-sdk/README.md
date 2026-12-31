# SDKWork Agent Backend SDK

`sdkwork-agents-backend-sdk` is the backend/admin SDK family for the agent
domain.

| Field | Value |
| --- | --- |
| SDK family | `sdkwork-agents-backend-sdk` |
| API authority | `sdkwork-agents-backend-api` |
| API prefix | `/backend/v3/api` |
| TypeScript package | `@sdkwork/agents-backend-sdk` |
| SDK generator type | `backend` |
| Audience | Backend console, operators, automation, and control-plane integrations |

The authority OpenAPI is `openapi/sdkwork-agents-backend-api.openapi.yaml`.
The derived generator input is `openapi/sdkwork-agents-backend-api.sdkgen.yaml`.

Generated TypeScript transport output belongs under
`sdkwork-agents-backend-sdk-typescript/generated/server-openapi`.

## Generate

Run from repository root:

```powershell
node .\sdks\workspace-agent-sdkgen.mjs --family backend --mode dry-run
node .\sdks\workspace-agent-sdkgen.mjs --family backend --mode apply
```

The generator command uses:

```text
--standard-profile sdkwork-v3
--api-prefix /backend/v3/api
--package-name @sdkwork/agents-backend-sdk
```

## Consume

Backend console, operator tools, and control-plane integrations should consume
`@sdkwork/agents-backend-sdk`. User-facing clients must not consume this family.

## SDKWork Documentation Contract

Domain: intelligence
Capability: agent-backend-sdk
Package type: sdk-family
Status: standardized

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkBackendClient`

### Configuration

Configuration keys and runtime entrypoints are declared in `specs/component.spec.json`.

### SaaS/Private/Local Behavior

This module follows the canonical standards linked from `specs/component.spec.json`, including runtime configuration rules where applicable.

### Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module.

### Extension Points

Extension points are limited to declared public exports, runtime entrypoints, SDK clients, events, and config keys.

### Verification

- `node sdks/materialize-agent-v3-openapi-boundaries.mjs`
- `node sdks/sdkwork-agents-backend-sdk/bin/verify-sdk.mjs`
- `node sdks/test/verify-agent-sdk-ownership-boundaries.test.mjs`
- `node scripts/check-agent-sdk-workspace.mjs`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

## Agent category taxonomy

`agentCategories` exposes list, create/update (upsert by `categoryCode`), soft
delete and sibling move. Categories form a tenant-scoped tree of at most five
levels; `parentId` is nullable, `iconRef` stores a Drive logo reference, and
`tags` / `attributes` carry free-form taxonomy metadata. Delete is refused while
the category owns a subtree or a live agent references its code.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=0f2889c7ee6e5ffe7e3c01d4d8f0348fd812d46ab0f4eb40b93531af42278c0f template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Agent Business Backend API |
| SDK family | `sdkwork-agents-backend-sdk` |
| SDK owner | `sdkwork-agents` |
| API authority | `sdkwork-agents-backend-api` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkBackendClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `ai.agents` | `list` | `GET /backend/v3/api/ai/agents` | dual-token | `ai.agents.list` | List managed agents for backend administration |
| `ai.agents` | `create` | `POST /backend/v3/api/ai/agents` | dual-token | `ai.agents.create` | Create a managed agent |
| `ai.agents.summary` | `retrieve` | `GET /backend/v3/api/ai/agents/summary` | dual-token | `ai.agents.summary.retrieve` | Summarize managed agents for backend administration |
| `ai.agents.visibilityPolicy` | `retrieve` | `GET /backend/v3/api/ai/agents/visibility_policy` | dual-token | `ai.agents.visibilityPolicy.retrieve` | Retrieve the Agent catalog role-visibility policy |
| `ai.agents.visibilityPolicy` | `update` | `PUT /backend/v3/api/ai/agents/visibility_policy` | dual-token | `ai.agents.visibilityPolicy.update` | Update the Agent catalog role-visibility policy |
| `ai.agents` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}` | dual-token | `ai.agents.retrieve` | Retrieve one managed agent |
| `ai.agents` | `update` | `PATCH /backend/v3/api/ai/agents/{agentId}` | dual-token | `ai.agents.update` | Update one managed agent |
| `ai.agents.status` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/status` | dual-token | `ai.agents.status.create` | Update managed agent status |
| `ai.agents` | `bulkStatus` | `POST /backend/v3/api/ai/agents/bulk_status` | dual-token | `ai.agents.bulkStatus` | Bulk-update managed agent statuses |
| `ai.agents` | `restore` | `POST /backend/v3/api/ai/agents/{agentId}/restore` | dual-token | `ai.agents.restore` | Restore one soft-deleted managed agent |
| `ai.agents.auditEvents` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/audit_events` | dual-token | `ai.agents.auditEvents.list` | List managed agent audit events |
| `ai.agents.providerBindings` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/provider_bindings` | dual-token | `ai.agents.providerBindings.list` | List provider bindings for one managed agent |
| `ai.agents.providerBindings` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/provider_bindings` | dual-token | `ai.agents.providerBindings.create` | Create a provider binding for one managed agent |
| `ai.agents.providerBindings` | `activate` | `POST /backend/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate` | dual-token | `ai.agents.providerBindings.activate` | Activate one managed agent provider binding |
| `ai.agents.organizationSessions` | `list` | `GET /backend/v3/api/ai/sessions` | dual-token | `ai.agents.organizationSessions.list` | List managed agent sessions for the verified organization |
| `ai.agents.sessions` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions` | dual-token | `ai.agents.sessions.list` | List agent sessions for one managed agent |
| `ai.agents.sessions` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/sessions` | dual-token | `ai.agents.sessions.create` | Create a agent session for one managed agent |
| `ai.agents.sessions` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | dual-token | `ai.agents.sessions.retrieve` | Retrieve one agent session |
| `ai.agents.sessions` | `close` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close` | dual-token | `ai.agents.sessions.close` | Close one agent session |
| `ai.agents.sessionItems` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items` | dual-token | `ai.agents.sessionItems.list` | List ordered items for one agent session |
| `ai.agents.sessionItems` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}` | dual-token | `ai.agents.sessionItems.retrieve` | Retrieve one agent session item |
| `ai.agents.turns` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | dual-token | `ai.agents.turns.list` | List durable turns for one agent session |
| `ai.agents.turns` | `stream` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | dual-token | `ai.agents.turns.stream` | Create one idempotent agent turn |
| `ai.agents.turns` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}` | dual-token | `ai.agents.turns.retrieve` | Retrieve one durable agent turn |
| `ai.agents.turns` | `cancel` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel` | dual-token | `ai.agents.turns.cancel` | Request cancellation of one agent turn |
| `ai.agents.interactions` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | dual-token | `ai.agents.interactions.list` | List durable interactions for one agent session |
| `ai.agents.interactions` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | dual-token | `ai.agents.interactions.create` | Create one durable typed or legacy agent interaction |
| `ai.agents.interactions` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}` | dual-token | `ai.agents.interactions.retrieve` | Retrieve one durable agent interaction |
| `ai.agents.interactions` | `claim` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim` | dual-token | `ai.agents.interactions.claim` | Claim one pending agent interaction for exclusive resolution |
| `ai.agents.interactions` | `approve` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve` | dual-token | `ai.agents.interactions.approve` | Approve or reject one approval interaction |
| `ai.agents.interactions` | `answer` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer` | dual-token | `ai.agents.interactions.answer` | Answer or reject one user-question interaction |
| `ai.agents.interactions` | `resolve` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve` | dual-token | `ai.agents.interactions.resolve` | Resolve one typed agent interaction |
| `ai.agents.checkpoints` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | dual-token | `ai.agents.checkpoints.list` | List resumable checkpoints for one agent session |
| `ai.agents.checkpoints` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | dual-token | `ai.agents.checkpoints.create` | Create one bounded agent session checkpoint |
| `ai.agents.checkpoints` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}` | dual-token | `ai.agents.checkpoints.retrieve` | Retrieve one agent session checkpoint |
| `ai.agents.checkpoints` | `restore` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore` | dual-token | `ai.agents.checkpoints.restore` | Restore one resumable agent session checkpoint |
| `ai.agents.checkpoints` | `invalidate` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate` | dual-token | `ai.agents.checkpoints.invalidate` | Invalidate one agent session checkpoint |
| `ai.agents.sessionRuntimeBindings` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | dual-token | `ai.agents.sessionRuntimeBindings.list` | List runtime bindings for one agent session |
| `ai.agents.sessionRuntimeBindings` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | dual-token | `ai.agents.sessionRuntimeBindings.create` | Create the current runtime binding for one agent session |
| `ai.agents.sessionRuntimeBindings` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | dual-token | `ai.agents.sessionRuntimeBindings.retrieve` | Retrieve one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `update` | `PATCH /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | dual-token | `ai.agents.sessionRuntimeBindings.update` | Update one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `activate` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate` | dual-token | `ai.agents.sessionRuntimeBindings.activate` | Activate one agent session runtime binding as current |
| `ai.agents.sessionRuntimeBindings` | `deactivate` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate` | dual-token | `ai.agents.sessionRuntimeBindings.deactivate` | Deactivate one agent session runtime binding |
| `ai.agents.tasks` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/tasks` | dual-token | `ai.agents.tasks.list` | List scheduled tasks for one managed agent |
| `ai.agents.tasks` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/tasks` | dual-token | `ai.agents.tasks.create` | Create a scheduled task for one managed agent |
| `ai.agents.tasks` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}` | dual-token | `ai.agents.tasks.retrieve` | Retrieve one scheduled task |
| `ai.agents.tasks` | `update` | `PUT /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}` | dual-token | `ai.agents.tasks.update` | Replace one scheduled task definition and execution policy |
| `ai.agents.tasks` | `pause` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause` | dual-token | `ai.agents.tasks.pause` | Pause future materialization for one scheduled task |
| `ai.agents.tasks` | `resume` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume` | dual-token | `ai.agents.tasks.resume` | Resume future materialization for one paused scheduled task |
| `ai.agents.tasks` | `cancel` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel` | dual-token | `ai.agents.tasks.cancel` | Cancel one scheduled task |
| `ai.agents.tasks` | `execute` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute` | dual-token | `ai.agents.tasks.execute` | Materialize one idempotent manual Run for an active scheduled task |
| `ai.agents.taskRuns` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs` | dual-token | `ai.agents.taskRuns.list` | List Runs for one scheduled task using opaque keyset pagination |
| `ai.agents.taskRuns` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}` | dual-token | `ai.agents.taskRuns.retrieve` | Retrieve one scheduled task Run |
| `ai.agents.taskRuns` | `retry` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry` | dual-token | `ai.agents.taskRuns.retry` | Create an idempotent business retry Run from a terminal Run |
| `ai.agents.taskRuns` | `cancel` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel` | dual-token | `ai.agents.taskRuns.cancel` | Cancel a pending Run or request cancellation and reconciliation for an active Run |
| `ai.agents.taskRunAttempts` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts` | dual-token | `ai.agents.taskRunAttempts.list` | List execution Attempts for one scheduled task Run |
| `ai.agents.taskRuns` | `reconcile` | `POST /backend/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/reconcile` | dual-token | `ai.agents.taskRuns.reconcile` | Reconcile an indeterminate task Run to a verified terminal outcome |
| `ai.agents.sessions` | `archive` | `POST /backend/v3/api/ai/agents/{agentId}/sessions/{sessionId}/archive` | dual-token | `ai.agents.sessions.archive` | Archive one agent session |
| `ai.agents.compositionSlots` | `list` | `GET /backend/v3/api/ai/agents/{agentId}/composition_slots` | dual-token | `ai.agents.compositionSlots.list` | List composition slots for one managed agent |
| `ai.agents.compositionSlots` | `create` | `POST /backend/v3/api/ai/agents/{agentId}/composition_slots` | dual-token | `ai.agents.compositionSlots.create` | Create a composition slot for one managed agent |
| `ai.agents.compositionSlots` | `retrieve` | `GET /backend/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.retrieve` | Retrieve one managed agent composition slot |
| `ai.agents.compositionSlots` | `update` | `PATCH /backend/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.update` | Update one managed agent composition slot |
| `ai.agents.compositionSlots` | `delete` | `DELETE /backend/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.delete` | Delete one managed agent composition slot |
| `ai.executionHosts` | `list` | `GET /backend/v3/api/ai/execution_hosts` | dual-token | `ai.executionHosts.list` | List execution hosts for scheduler administration |
| `ai.executionHosts` | `retrieve` | `GET /backend/v3/api/ai/execution_hosts/{hostId}` | dual-token | `ai.executionHosts.retrieve` | Read one execution host |
| `ai.executionHosts` | `update` | `PUT /backend/v3/api/ai/execution_hosts/{hostId}` | dual-token | `ai.executionHosts.update` | Register or update one execution host |
| `ai.agents.tools` | `list` | `GET /backend/v3/api/ai/tools` | dual-token | `ai.agents.tools.list` | List media tool directory with tenant configuration (admin) |
| `ai.agents.tools` | `update` | `PUT /backend/v3/api/ai/tools/{toolId}/configuration` | dual-token | `ai.agents.tools.update` | Update one media tool tenant configuration (admin) |
| `ai.agentCategories` | `list` | `GET /backend/v3/api/ai/agent_categories` | dual-token | `ai.agentCategories.list` | List managed agent categories (admin) |
| `ai.agentCategories.public` | `list` | `GET /backend/v3/api/ai/agent_categories/public` | dual-token | `ai.agentCategories.public.list` | List public-market expert categories (admin) |
| `ai.agentCategories.public` | `import` | `POST /backend/v3/api/ai/agent_categories/public/{categoryCode}/import` | dual-token | `ai.agentCategories.public.import` | Import one public-market expert category (admin) |
| `ai.agentCategories.templates` | `retrieve` | `GET /backend/v3/api/ai/agent_categories/templates` | dual-token | `ai.agentCategories.templates.retrieve` | Retrieve expert category templates (admin) |
| `ai.agentCategories.templates` | `apply` | `POST /backend/v3/api/ai/agent_categories/templates/{templateCode}/apply` | dual-token | `ai.agentCategories.templates.apply` | Apply an expert category template (admin) |
| `ai.expertDataTemplates` | `retrieve` | `GET /backend/v3/api/ai/expert_data_templates` | dual-token | `ai.expertDataTemplates.retrieve` | Retrieve expert data templates (admin) |
| `ai.expertDataTemplates` | `apply` | `POST /backend/v3/api/ai/expert_data_templates/{templateCode}/apply` | dual-token | `ai.expertDataTemplates.apply` | Apply an expert data template (admin) |
| `ai.agentCategories` | `bulkStatus` | `POST /backend/v3/api/ai/agent_categories/bulk_status` | dual-token | `ai.agentCategories.bulkStatus` | Bulk-update agent category statuses (admin) |
| `ai.agentCategories` | `update` | `PUT /backend/v3/api/ai/agent_categories/{categoryCode}` | dual-token | `ai.agentCategories.update` | Upsert one managed agent category (admin) |
| `ai.agentCategories` | `delete` | `DELETE /backend/v3/api/ai/agent_categories/{categoryCode}` | dual-token | `ai.agentCategories.delete` | Soft-delete one managed agent category (admin) |
| `ai.agentCategories` | `move` | `POST /backend/v3/api/ai/agent_categories/{categoryCode}/move` | dual-token | `ai.agentCategories.move` | Move one managed agent category among its siblings (admin) |
| `ai.agents.usage.summary` | `retrieve` | `GET /backend/v3/api/ai/usage/summary` | dual-token | `ai.agents.usage.summary.retrieve` | Aggregate AI usage totals with member, department, and application dimensions |
| `ai.agents.usage.records` | `list` | `GET /backend/v3/api/ai/usage/records` | dual-token | `ai.agents.usage.records.list` | List turn-level AI usage records with member, department, and application filters |
| `ai.agents.usage.exports` | `create` | `POST /backend/v3/api/ai/usage/exports` | dual-token | `ai.agents.usage.exports.create` | Create an audited bounded CSV export of turn-level AI usage records |
| `ai.agents.experts.divisions` | `list` | `GET /backend/v3/api/ai/expert_divisions` | dual-token | `ai.agents.experts.divisions.list` | List expert catalog divisions (admin) |
| `ai.agents.experts` | `list` | `GET /backend/v3/api/ai/experts` | dual-token | `ai.agents.experts.list` | List experts (admin) |
| `ai.agents.experts.summary` | `retrieve` | `GET /backend/v3/api/ai/experts/summary` | dual-token | `ai.agents.experts.summary.retrieve` | Summarize experts (admin) |
| `ai.agents.experts.public` | `list` | `GET /backend/v3/api/ai/experts/public` | dual-token | `ai.agents.experts.public.list` | List public-market experts (admin) |
| `ai.agents.experts.public` | `import` | `POST /backend/v3/api/ai/experts/public/{slug}/import` | dual-token | `ai.agents.experts.public.import` | Import one public-market expert (admin) |
| `ai.agents.experts.public.publications` | `list` | `GET /backend/v3/api/ai/experts/public/publications` | dual-token | `ai.agents.experts.public.publications.list` | List organization public-market expert publications (admin) |
| `ai.agents.experts.public` | `publish` | `POST /backend/v3/api/ai/experts/public/{slug}/publish` | dual-token | `ai.agents.experts.public.publish` | Publish one organization expert to the public market (admin) |
| `ai.agents.experts.public` | `unpublish` | `POST /backend/v3/api/ai/experts/public/{slug}/unpublish` | dual-token | `ai.agents.experts.public.unpublish` | Unpublish one organization expert from the public market (admin) |
| `ai.agents.experts` | `retrieve` | `GET /backend/v3/api/ai/experts/{slug}` | dual-token | `ai.agents.experts.retrieve` | Retrieve one expert (admin) |
| `ai.agents.expertTeams` | `list` | `GET /backend/v3/api/ai/expert_teams` | dual-token | `ai.agents.expertTeams.list` | List expert teams (admin) |
| `ai.agents.expertTeams` | `create` | `POST /backend/v3/api/ai/expert_teams` | dual-token | `ai.agents.expertTeams.create` | Create one expert team (admin) |
| `ai.agents.expertTeams` | `retrieve` | `GET /backend/v3/api/ai/expert_teams/{teamId}` | dual-token | `ai.agents.expertTeams.retrieve` | Retrieve one expert team (admin) |
| `ai.agents.expertTeams` | `update` | `PUT /backend/v3/api/ai/expert_teams/{teamId}` | dual-token | `ai.agents.expertTeams.update` | Replace one expert team (admin) |
| `ai.agents.expertTeams` | `delete` | `DELETE /backend/v3/api/ai/expert_teams/{teamId}` | dual-token | `ai.agents.expertTeams.delete` | Delete one expert team (admin) |
| `ai.agents.expertTeamRoles` | `update` | `PUT /backend/v3/api/ai/expert_teams/{teamId}/roles` | dual-token | `ai.agents.expertTeamRoles.update` | Replace the IAM roles of one expert team (admin) |
| `ai.agents.expertPersonas` | `list` | `GET /backend/v3/api/ai/expert_personas` | dual-token | `ai.agents.expertPersonas.list` | List expert personas for one locale (admin) |
| `ai.agents.expertCollections` | `list` | `GET /backend/v3/api/ai/expert_collections` | dual-token | `ai.agents.expertCollections.list` | List expert collections (admin) |
| `ai.agents.featuredShelves` | `list` | `GET /backend/v3/api/experts/featured_shelves` | dual-token | `ai.agents.featuredShelves.list` | List curated expert shelves (admin) |
| `ai.agents.featuredShelves.public` | `list` | `GET /backend/v3/api/experts/featured_shelves/public` | dual-token | `ai.agents.featuredShelves.public.list` | List public-market curated expert shelves (admin) |
| `ai.agents.featuredShelves.public` | `import` | `POST /backend/v3/api/experts/featured_shelves/public/{shelfCode}/import` | dual-token | `ai.agents.featuredShelves.public.import` | Import one public-market curated expert shelf (admin) |
| `ai.agents.featuredShelves` | `update` | `PUT /backend/v3/api/experts/featured_shelves/{scope}/{shelfCode}` | dual-token | `ai.agents.featuredShelves.update` | Place or replace one curated expert shelf (admin) |
| `ai.agents.featuredShelves` | `delete` | `DELETE /backend/v3/api/experts/featured_shelves/{scope}/{shelfCode}` | dual-token | `ai.agents.featuredShelves.delete` | Remove one curated expert shelf (admin) |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/agents-backend-sdk` | `npm install @sdkwork/agents-backend-sdk` | `sdkwork-agents-backend-sdk-typescript` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | typescript: @sdkwork/iam-backend-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [agents-backend-sdk-integration/SKILL.md](skills/agents-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-agents-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
