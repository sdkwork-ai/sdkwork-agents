# SDKWork Agent App SDK

`sdkwork-agents-app-sdk` is the app/client SDK family for the agent domain.

| Field | Value |
| --- | --- |
| SDK family | `sdkwork-agents-app-sdk` |
| API authority | `sdkwork-agents-app-api` |
| API prefix | `/app/v3/api` |
| TypeScript package | `@sdkwork/agents-app-sdk` |
| SDK generator type | `app` |
| Audience | App, desktop, mobile, H5, and user-facing clients |

The authority OpenAPI is `openapi/sdkwork-agents-app-api.openapi.yaml`.
The derived generator input is `openapi/sdkwork-agents-app-api.sdkgen.yaml`.

Generated TypeScript transport output belongs under
`sdkwork-agents-app-sdk-typescript/generated/server-openapi`.

## Generate

Run from repository root:

```powershell
node .\sdks\workspace-agent-sdkgen.mjs --family app --mode dry-run
node .\sdks\workspace-agent-sdkgen.mjs --family app --mode apply
```

The generator command uses:

```text
--standard-profile sdkwork-v3
--api-prefix /app/v3/api
--package-name @sdkwork/agents-app-sdk
```

## Consume

User-facing clients should consume `@sdkwork/agents-app-sdk` or approved
service facades built on it. They must not call `/backend/v3/api`.

`createClient` and `SdkworkAppClient` accept the resolved App API surface URL,
which must end with `/app/v3/api`. The composed facade maps that surface URL to
the generator-owned transport root, so callers must not strip or append the API
prefix themselves.

## SDKWork Documentation Contract

Domain: intelligence
Capability: agent-app-sdk
Package type: sdk-family
Status: standardized

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkAppClient`

### Configuration

Configuration keys and runtime entrypoints are declared in `specs/component.spec.json`.

### SaaS/Private/Local Behavior

This module follows the canonical standards linked from `specs/component.spec.json`, including deployment and runtime configuration rules where applicable.

### Security

Do not add secrets, live tokens, manual auth headers, or app-local credential handling to this module.

### Extension Points

Extension points are limited to declared public exports, runtime entrypoints, SDK clients, events, and config keys.

### Verification

- `node sdks/materialize-agent-v3-openapi-boundaries.mjs`
- `node sdks/sdkwork-agents-app-sdk/bin/verify-sdk.mjs`
- `node sdks/test/verify-agent-sdk-ownership-boundaries.test.mjs`
- `node scripts/check-agent-sdk-workspace.mjs`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=5fc2a450e6f28e411d3bf8187f17e761f8c54804ea4fa0b2fda69aec53bb64d6 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Agent Business App API |
| SDK family | `sdkwork-agents-app-sdk` |
| SDK owner | `sdkwork-agents` |
| API authority | `sdkwork-agents-app-api` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `SdkworkAppClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `ai.agents` | `list` | `GET /app/v3/api/ai/agents` | dual-token | `ai.agents.list` | List managed agents |
| `ai.agents` | `create` | `POST /app/v3/api/ai/agents` | dual-token | `ai.agents.create` | Create a managed agent |
| `ai.agents` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}` | dual-token | `ai.agents.retrieve` | Retrieve one managed agent |
| `ai.agents` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}` | dual-token | `ai.agents.update` | Update one managed agent |
| `ai.agents` | `delete` | `DELETE /app/v3/api/ai/agents/{agentId}` | dual-token | `ai.agents.delete` | Soft-delete one managed agent |
| `ai.agents` | `restore` | `POST /app/v3/api/ai/agents/{agentId}/restore` | dual-token | `ai.agents.restore` | Restore one soft-deleted managed agent |
| `ai.agents.toolkit` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/toolkit` | dual-token | `ai.agents.toolkit.retrieve` | Retrieve the effective MCP toolkit of one managed agent |
| `ai.agents.providerBindings` | `list` | `GET /app/v3/api/ai/agents/{agentId}/provider_bindings` | dual-token | `ai.agents.providerBindings.list` | List provider bindings for one managed agent |
| `ai.agents.providerBindings` | `create` | `POST /app/v3/api/ai/agents/{agentId}/provider_bindings` | dual-token | `ai.agents.providerBindings.create` | Create a provider binding for one managed agent |
| `ai.agents.providerBindings` | `activate` | `POST /app/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate` | dual-token | `ai.agents.providerBindings.activate` | Activate one managed agent provider binding |
| `ai.agents.previewResponses` | `create` | `POST /app/v3/api/ai/agents/{agentId}/preview_responses` | dual-token | `ai.agents.previewResponses.create` | Create a preview response for one managed agent |
| `ai.agents.promptOptimizations` | `create` | `POST /app/v3/api/ai/agents/{agentId}/prompt_optimizations` | dual-token | `ai.agents.promptOptimizations.create` | Create a prompt optimization for one managed agent |
| `ai.agents.growth` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/growth` | dual-token | `ai.agents.growth.retrieve` | Retrieve per-agent growth (pet-raising) state |
| `ai.agents.growth.interactions` | `create` | `POST /app/v3/api/ai/agents/{agentId}/growth/interactions` | dual-token | `ai.agents.growth.interactions.create` | Apply a pet-raising interaction to per-agent growth |
| `ai.agents.calls` | `list` | `GET /app/v3/api/ai/agents/{agentId}/calls` | dual-token | `ai.agents.calls.list` | List structured agent calls |
| `ai.agents.calls` | `create` | `POST /app/v3/api/ai/agents/{agentId}/calls` | dual-token | `ai.agents.calls.create` | Execute one structured agent call |
| `ai.agents.calls` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/calls/{executionId}` | dual-token | `ai.agents.calls.retrieve` | Retrieve one structured agent call |
| `ai.agents.versions` | `list` | `GET /app/v3/api/ai/agents/{agentId}/versions` | dual-token | `ai.agents.versions.list` | List agent versions |
| `ai.agents.versions` | `create` | `POST /app/v3/api/ai/agents/{agentId}/versions` | dual-token | `ai.agents.versions.create` | Snapshot the current agent definition as a version |
| `ai.agents.versions` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/versions/{versionId}` | dual-token | `ai.agents.versions.retrieve` | Retrieve one agent version |
| `ai.agents.versions` | `activate` | `POST /app/v3/api/ai/agents/{agentId}/versions/{versionId}/activate` | dual-token | `ai.agents.versions.activate` | Activate an agent version |
| `ai.agents.usage.summary` | `retrieve` | `GET /app/v3/api/ai/usage/summary` | dual-token | `ai.agents.usage.summary.retrieve` | Aggregate usage totals |
| `ai.agents.usage.records` | `list` | `GET /app/v3/api/ai/usage/records` | dual-token | `ai.agents.usage.records.list` | List usage records |
| `ai.agents.webhooks` | `list` | `GET /app/v3/api/ai/webhooks` | dual-token | `ai.agents.webhooks.list` | List webhook subscriptions |
| `ai.agents.webhooks` | `create` | `POST /app/v3/api/ai/webhooks` | dual-token | `ai.agents.webhooks.create` | Register a webhook subscription |
| `ai.agents.webhooks` | `retrieve` | `GET /app/v3/api/ai/webhooks/{webhookId}` | dual-token | `ai.agents.webhooks.retrieve` | Retrieve one webhook subscription |
| `ai.agents.webhooks` | `delete` | `DELETE /app/v3/api/ai/webhooks/{webhookId}` | dual-token | `ai.agents.webhooks.delete` | Delete a webhook subscription |
| `ai.agents.webhooks` | `test` | `POST /app/v3/api/ai/webhooks/{webhookId}/test` | dual-token | `ai.agents.webhooks.test` | Send a signed test delivery |
| `ai.agents.workspaces` | `list` | `GET /app/v3/api/ai/workspaces` | dual-token | `ai.agents.workspaces.list` | List Workspaces for the current user |
| `ai.agents.workspaces` | `create` | `POST /app/v3/api/ai/workspaces` | dual-token | `ai.agents.workspaces.create` | Create a Workspace for the current user |
| `ai.agents.workspaces` | `default` | `POST /app/v3/api/ai/workspaces/default` | dual-token | `ai.agents.workspaces.default` | Ensure the current user has a default Workspace |
| `ai.agents.workspaces` | `retrieve` | `GET /app/v3/api/ai/workspaces/{workspaceId}` | dual-token | `ai.agents.workspaces.retrieve` | Retrieve a Workspace owned by the current user |
| `ai.agents.workspaces` | `update` | `PATCH /app/v3/api/ai/workspaces/{workspaceId}` | dual-token | `ai.agents.workspaces.update` | Update a Workspace owned by the current user |
| `ai.agents.workspaces` | `delete` | `DELETE /app/v3/api/ai/workspaces/{workspaceId}` | dual-token | `ai.agents.workspaces.delete` | Soft-delete an empty, non-default Workspace |
| `ai.agents.workspaces` | `archive` | `POST /app/v3/api/ai/workspaces/{workspaceId}/archive` | dual-token | `ai.agents.workspaces.archive` | Archive an empty, non-default Workspace |
| `ai.agents.projects` | `list` | `GET /app/v3/api/ai/projects` | dual-token | `ai.agents.projects.list` | List agent projects for the current user |
| `ai.agents.projects` | `create` | `POST /app/v3/api/ai/projects` | dual-token | `ai.agents.projects.create` | Create an agent project |
| `ai.agents.projects` | `import` | `POST /app/v3/api/ai/projects/import` | dual-token | `ai.agents.projects.import` | Import or reopen a Workspace-scoped Drive sandbox project |
| `ai.agents.projects` | `retrieve` | `GET /app/v3/api/ai/projects/{projectId}` | dual-token | `ai.agents.projects.retrieve` | Retrieve an agent project |
| `ai.agents.projects` | `update` | `PATCH /app/v3/api/ai/projects/{projectId}` | dual-token | `ai.agents.projects.update` | Update an agent project |
| `ai.agents.projects` | `delete` | `DELETE /app/v3/api/ai/projects/{projectId}` | dual-token | `ai.agents.projects.delete` | Soft-delete an agent project |
| `ai.agents.projects` | `archive` | `POST /app/v3/api/ai/projects/{projectId}/archive` | dual-token | `ai.agents.projects.archive` | Archive an agent project |
| `ai.agents.projectCompositionSlots` | `list` | `GET /app/v3/api/ai/projects/{projectId}/composition_slots` | dual-token | `ai.agents.projectCompositionSlots.list` | List composition slots for an agent project |
| `ai.agents.projectCompositionSlots` | `create` | `POST /app/v3/api/ai/projects/{projectId}/composition_slots` | dual-token | `ai.agents.projectCompositionSlots.create` | Add a composition slot to an agent project |
| `ai.agents.projectCompositionSlots` | `retrieve` | `GET /app/v3/api/ai/projects/{projectId}/composition_slots/{slotId}` | dual-token | `ai.agents.projectCompositionSlots.retrieve` | Retrieve a project composition slot |
| `ai.agents.projectCompositionSlots` | `update` | `PATCH /app/v3/api/ai/projects/{projectId}/composition_slots/{slotId}` | dual-token | `ai.agents.projectCompositionSlots.update` | Update a project composition slot |
| `ai.agents.projectCompositionSlots` | `delete` | `DELETE /app/v3/api/ai/projects/{projectId}/composition_slots/{slotId}` | dual-token | `ai.agents.projectCompositionSlots.delete` | Soft-delete a project composition slot |
| `ai.agents.workspaceSessions` | `list` | `GET /app/v3/api/ai/workspaces/{workspaceId}/sessions` | dual-token | `ai.agents.workspaceSessions.list` | List agent sessions for one workspace |
| `ai.agents.projectSessions` | `list` | `GET /app/v3/api/ai/projects/{projectId}/sessions` | dual-token | `ai.agents.projectSessions.list` | List agent sessions for one project |
| `ai.agents.projectSessions` | `create` | `POST /app/v3/api/ai/projects/{projectId}/sessions` | dual-token | `ai.agents.projectSessions.create` | Create an agent session in one project |
| `ai.agents.projectSessions` | `synchronize` | `POST /app/v3/api/ai/projects/{projectId}/sessions/synchronize` | dual-token | `ai.agents.projectSessions.synchronize` | Synchronize provider Session inventory for one project |
| `ai.agents.projectSessions` | `retrieve` | `GET /app/v3/api/ai/projects/{projectId}/sessions/{sessionId}` | dual-token | `ai.agents.projectSessions.retrieve` | Retrieve one project-scoped agent Session |
| `ai.agents.sessionActivitySummaries` | `list` | `GET /app/v3/api/ai/session_activity_summaries` | dual-token | `ai.agents.sessionActivitySummaries.list` | List the authenticated owner's current Session activity snapshot |
| `ai.agents.sessions` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions` | dual-token | `ai.agents.sessions.list` | List agent sessions for one managed agent |
| `ai.agents.sessions` | `create` | `POST /app/v3/api/ai/agents/{agentId}/sessions` | dual-token | `ai.agents.sessions.create` | Create a agent session for one managed agent |
| `ai.agents.sessionUserStates` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/user_states` | dual-token | `ai.agents.sessionUserStates.list` | List per-user state for agent sessions owned by the authenticated user |
| `ai.agents.sessions` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | dual-token | `ai.agents.sessions.retrieve` | Retrieve one agent session |
| `ai.agents.sessions` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | dual-token | `ai.agents.sessions.update` | Rename or move one agent session |
| `ai.agents.sessions` | `delete` | `DELETE /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | dual-token | `ai.agents.sessions.delete` | Soft delete one agent session |
| `ai.agents.sessions` | `close` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close` | dual-token | `ai.agents.sessions.close` | Close one agent session |
| `ai.agents.sessionUserStates` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/user_state` | dual-token | `ai.agents.sessionUserStates.retrieve` | Retrieve the authenticated user's state for one agent session |
| `ai.agents.sessionUserStates` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/user_state` | dual-token | `ai.agents.sessionUserStates.update` | Update the authenticated user's state for one agent session |
| `ai.agents.itemFeedback` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/item_feedback` | dual-token | `ai.agents.itemFeedback.list` | List item feedback for one agent session |
| `ai.agents.sessionItems` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items` | dual-token | `ai.agents.sessionItems.list` | List ordered items for one agent session |
| `ai.agents.sessionItems` | `synchronize` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/synchronize` | dual-token | `ai.agents.sessionItems.synchronize` | Synchronize provider Session history for one Session |
| `ai.agents.sessionItems` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}` | dual-token | `ai.agents.sessionItems.retrieve` | Retrieve one agent session item |
| `ai.agents.itemFeedback` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}/feedback` | dual-token | `ai.agents.itemFeedback.update` | Create, update, or clear feedback for one agent session item |
| `ai.agents.turns` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | dual-token | `ai.agents.turns.list` | List durable turns for one agent session |
| `ai.agents.turns` | `stream` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | dual-token | `ai.agents.turns.stream` | Create one idempotent agent turn |
| `ai.agents.turns` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}` | dual-token | `ai.agents.turns.retrieve` | Retrieve one durable agent turn |
| `ai.agents.turns` | `cancel` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel` | dual-token | `ai.agents.turns.cancel` | Request cancellation of one agent turn |
| `ai.agents.turnInputQueueEntries` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue` | dual-token | `ai.agents.turnInputQueueEntries.list` | List durable queued Turn inputs for one Session |
| `ai.agents.turnInputQueueEntries` | `create` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue` | dual-token | `ai.agents.turnInputQueueEntries.create` | Persist one user input in the Session Turn queue |
| `ai.agents.turnInputQueueEntries` | `clear` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/clear` | dual-token | `ai.agents.turnInputQueueEntries.clear` | Remove all non-executing inputs from the Session Turn queue |
| `ai.agents.turnInputQueueEntries` | `reorder` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/reorder` | dual-token | `ai.agents.turnInputQueueEntries.reorder` | Atomically reorder all non-executing inputs in the Session Turn queue |
| `ai.agents.turnInputQueueEntries` | `claimNext` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/claim_next` | dual-token | `ai.agents.turnInputQueueEntries.claimNext` | Reconcile and lease the FIFO head when the Session has no active Turn |
| `ai.agents.turnInputQueueEntries` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}` | dual-token | `ai.agents.turnInputQueueEntries.update` | Update one non-executing queued Turn input |
| `ai.agents.turnInputQueueEntries` | `delete` | `DELETE /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}` | dual-token | `ai.agents.turnInputQueueEntries.delete` | Delete one non-executing queued Turn input |
| `ai.agents.turnInputQueueEntries` | `fail` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}/fail` | dual-token | `ai.agents.turnInputQueueEntries.fail` | Mark one claimed queue entry failed and pause automatic execution |
| `ai.agents.turnInputQueueEntries` | `retry` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turn_input_queue/{queueEntryId}/retry` | dual-token | `ai.agents.turnInputQueueEntries.retry` | Reset one failed queued Turn input for an explicit retry |
| `ai.agents.interactions` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | dual-token | `ai.agents.interactions.list` | List durable interactions for one agent session |
| `ai.agents.interactions` | `create` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | dual-token | `ai.agents.interactions.create` | Create one durable typed or legacy agent interaction |
| `ai.agents.interactions` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}` | dual-token | `ai.agents.interactions.retrieve` | Retrieve one durable agent interaction |
| `ai.agents.interactions` | `claim` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim` | dual-token | `ai.agents.interactions.claim` | Claim one pending agent interaction for exclusive resolution |
| `ai.agents.interactions` | `approve` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve` | dual-token | `ai.agents.interactions.approve` | Approve or reject one approval interaction |
| `ai.agents.interactions` | `answer` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer` | dual-token | `ai.agents.interactions.answer` | Answer or reject one user-question interaction |
| `ai.agents.interactions` | `resolve` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve` | dual-token | `ai.agents.interactions.resolve` | Resolve one typed agent interaction |
| `ai.agents.checkpoints` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | dual-token | `ai.agents.checkpoints.list` | List resumable checkpoints for one agent session |
| `ai.agents.checkpoints` | `create` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | dual-token | `ai.agents.checkpoints.create` | Create one bounded agent session checkpoint |
| `ai.agents.checkpoints` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}` | dual-token | `ai.agents.checkpoints.retrieve` | Retrieve one agent session checkpoint |
| `ai.agents.checkpoints` | `restore` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore` | dual-token | `ai.agents.checkpoints.restore` | Restore one resumable agent session checkpoint |
| `ai.agents.checkpoints` | `invalidate` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate` | dual-token | `ai.agents.checkpoints.invalidate` | Invalidate one agent session checkpoint |
| `ai.agents.sessionRuntimeBindings` | `list` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | dual-token | `ai.agents.sessionRuntimeBindings.list` | List runtime bindings for one agent session |
| `ai.agents.sessionRuntimeBindings` | `create` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | dual-token | `ai.agents.sessionRuntimeBindings.create` | Create the current runtime binding for one agent session |
| `ai.agents.sessionRuntimeBindings` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | dual-token | `ai.agents.sessionRuntimeBindings.retrieve` | Retrieve one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | dual-token | `ai.agents.sessionRuntimeBindings.update` | Update one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `activate` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate` | dual-token | `ai.agents.sessionRuntimeBindings.activate` | Activate one agent session runtime binding as current |
| `ai.agents.sessionRuntimeBindings` | `deactivate` | `POST /app/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate` | dual-token | `ai.agents.sessionRuntimeBindings.deactivate` | Deactivate one agent session runtime binding |
| `ai.agents.tasks` | `list` | `GET /app/v3/api/ai/agents/{agentId}/tasks` | dual-token | `ai.agents.tasks.list` | List scheduled tasks for one managed agent |
| `ai.agents.tasks` | `create` | `POST /app/v3/api/ai/agents/{agentId}/tasks` | dual-token | `ai.agents.tasks.create` | Create a scheduled task for one managed agent |
| `ai.agents.tasks` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/tasks/{taskId}` | dual-token | `ai.agents.tasks.retrieve` | Retrieve one scheduled task |
| `ai.agents.tasks` | `update` | `PUT /app/v3/api/ai/agents/{agentId}/tasks/{taskId}` | dual-token | `ai.agents.tasks.update` | Replace one scheduled task definition and execution policy |
| `ai.agents.tasks` | `pause` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause` | dual-token | `ai.agents.tasks.pause` | Pause future materialization for one scheduled task |
| `ai.agents.tasks` | `resume` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume` | dual-token | `ai.agents.tasks.resume` | Resume future materialization for one paused scheduled task |
| `ai.agents.tasks` | `cancel` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel` | dual-token | `ai.agents.tasks.cancel` | Cancel one scheduled task |
| `ai.agents.tasks` | `execute` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute` | dual-token | `ai.agents.tasks.execute` | Materialize one idempotent manual Run for an active scheduled task |
| `ai.agents.taskRuns` | `list` | `GET /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs` | dual-token | `ai.agents.taskRuns.list` | List Runs for one scheduled task using opaque keyset pagination |
| `ai.agents.taskRuns` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}` | dual-token | `ai.agents.taskRuns.retrieve` | Retrieve one scheduled task Run |
| `ai.agents.taskRuns` | `retry` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry` | dual-token | `ai.agents.taskRuns.retry` | Create an idempotent business retry Run from a terminal Run |
| `ai.agents.taskRuns` | `cancel` | `POST /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel` | dual-token | `ai.agents.taskRuns.cancel` | Cancel a pending Run or request cancellation and reconciliation for an active Run |
| `ai.agents.taskRunAttempts` | `list` | `GET /app/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts` | dual-token | `ai.agents.taskRunAttempts.list` | List execution Attempts for one scheduled task Run |
| `ai.agents.compositionSlots` | `list` | `GET /app/v3/api/ai/agents/{agentId}/composition_slots` | dual-token | `ai.agents.compositionSlots.list` | List composition slots for one managed agent |
| `ai.agents.compositionSlots` | `create` | `POST /app/v3/api/ai/agents/{agentId}/composition_slots` | dual-token | `ai.agents.compositionSlots.create` | Create a composition slot for one managed agent |
| `ai.agents.compositionSlots` | `retrieve` | `GET /app/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.retrieve` | Retrieve one managed agent composition slot |
| `ai.agents.compositionSlots` | `update` | `PATCH /app/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.update` | Update one managed agent composition slot |
| `ai.agents.compositionSlots` | `delete` | `DELETE /app/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | dual-token | `ai.agents.compositionSlots.delete` | Delete one managed agent composition slot |
| `ai.agents.agentEngines` | `list` | `GET /app/v3/api/ai/agent_engines` | dual-token | `ai.agents.agentEngines.list` | List canonical agent-engine catalog |
| `ai.agents.modelConfigurations` | `apply` | `POST /app/v3/api/ai/model_configurations/apply` | dual-token | `ai.agents.modelConfigurations.apply` | Apply one unified model configuration to an Agent provider |
| `ai.agents.modelSelections` | `apply` | `POST /app/v3/api/ai/model_selections/apply` | dual-token | `ai.agents.modelSelections.apply` | Apply a catalog or saved custom model selection to an Agent provider |
| `ai.agents.modelConfigurations` | `list` | `GET /app/v3/api/ai/model_configurations` | dual-token | `ai.agents.modelConfigurations.list` | List applied model configuration profiles |
| `ai.agents.modelConfigurations` | `retrieve` | `GET /app/v3/api/ai/model_configurations/{engineId}/{profileId}` | dual-token | `ai.agents.modelConfigurations.retrieve` | Get one applied model configuration profile |
| `ai.agents.modelConfigurations` | `list` | `GET /app/v3/api/ai/model_configurations/{engineId}/config_file` | dual-token | `ai.agents.modelConfigurations.list` | Read the provider-native configuration file with credentials masked |
| `ai.agents.modelConfigurations` | `retrieve` | `GET /app/v3/api/ai/model_configurations/{engineId}/{profileId}/status` | dual-token | `ai.agents.modelConfigurations.retrieve` | Read back the provider-native config state and detect drift |
| `ai.agents.modelConfigurations` | `archive` | `POST /app/v3/api/ai/model_configurations/{engineId}/{profileId}/archive` | dual-token | `ai.agents.modelConfigurations.archive` | Archive a model configuration profile and dematerialize the provider config |
| `ai.agents.modelConfigurations` | `migrate` | `POST /app/v3/api/ai/model_configurations/migrate` | dual-token | `ai.agents.modelConfigurations.migrate` | Plan and execute a model configuration profile upgrade |
| `ai.agents.mcpServers` | `list` | `GET /app/v3/api/ai/mcp_servers` | dual-token | `ai.agents.mcpServers.list` | List MCP marketplace entries from agent composition slots |
| `ai.agents.tools` | `list` | `GET /app/v3/api/ai/tools` | dual-token | `ai.agents.tools.list` | List media tool directory with effective tenant configuration |
| `ai.agents.tools` | `invoke` | `POST /app/v3/api/ai/tools/{toolId}/invoke` | dual-token | `ai.agents.tools.invoke` | Invoke one media tool (optional saveToDrive persistence) |
| `ai.agents.assets` | `list` | `GET /app/v3/api/ai/assets` | dual-token | `ai.agents.assets.list` | List generated media assets persisted to Drive |
| `ai.experts.divisions` | `list` | `GET /app/v3/api/ai/expert_divisions` | dual-token | `ai.experts.divisions.list` | List expert divisions |
| `ai.experts` | `list` | `GET /app/v3/api/ai/experts` | dual-token | `ai.experts.list` | List experts |
| `ai.experts` | `retrieve` | `GET /app/v3/api/ai/experts/{slug}` | dual-token | `ai.experts.retrieve` | Retrieve one expert |
| `ai.expertTeams` | `list` | `GET /app/v3/api/ai/expert_teams` | dual-token | `ai.expertTeams.list` | List expert teams |
| `ai.expertTeams` | `retrieve` | `GET /app/v3/api/ai/expert_teams/{teamId}` | dual-token | `ai.expertTeams.retrieve` | Retrieve one expert team |
| `ai.expertPersonas` | `list` | `GET /app/v3/api/ai/expert_personas` | dual-token | `ai.expertPersonas.list` | List expert personas for one locale |
| `ai.expertCollections` | `list` | `GET /app/v3/api/ai/expert_collections` | dual-token | `ai.expertCollections.list` | List expert collections |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/agents-app-sdk` | `npm install @sdkwork/agents-app-sdk` | `sdkwork-agents-app-sdk-typescript` | materialized |
| Flutter | `sdkwork_agents_app_sdk` | `flutter pub add sdkwork_agents_app_sdk` | `sdkwork-agents-app-sdk-flutter` | materialized |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-identity-and-session-capability | `sdkwork-iam-app-api` | `/app/v3/api` | typescript: @sdkwork/iam-app-sdk |
| `sdkwork-drive-app-sdk` | drive-uploader-file-storage-capability | `sdkwork-drive.app` | `/app/v3/api` | typescript: @sdkwork/drive-app-sdk |
| `sdkwork-prompts-app-sdk` | project-instructions-capability | `sdkwork-prompts-app-api` | `/app/v3/api` | typescript: @sdkwork/prompts-app-sdk |
| `sdkwork-memory-app-sdk` | project-memory-selection-capability | `sdkwork-memory.app` | `/app/v3/api` | typescript: @sdkwork/memory-app-sdk |
| `sdkwork-documents-app-sdk` | project-document-selection-capability | `sdkwork-documents-app-api` | `/app/v3/api` | typescript: @sdkwork/documents-app-sdk |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [agents-app-sdk-integration/SKILL.md](skills/agents-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-agents-app-sdk-typescript/generated/server-openapi/README.md`, `sdkwork-agents-app-sdk-flutter/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
