# SDKWork Agent SDK

`sdkwork-agents-sdk` is the developer/open SDK family for the agent domain.

| Field | Value |
| --- | --- |
| SDK family | `sdkwork-agents-sdk` |
| API authority | `sdkwork-agents-open-api` |
| API prefix | `/agent/v3/api` |
| TypeScript package | `@sdkwork/agents-sdk` |
| SDK generator type | `custom` until external `sdkwork-v3` generator supports `/agent/v3/api` |
| Audience | Developer and integration authors |

The authority OpenAPI is `openapi/sdkwork-agents-open-api.openapi.yaml`.
The derived generator input is `openapi/sdkwork-agents-open-api.sdkgen.yaml`.

Generated TypeScript transport output belongs under
`sdkwork-agents-sdk-typescript/generated/server-openapi`.

## Generate

Run from repository root:

```powershell
node .\sdks\workspace-agent-sdkgen.mjs --family open --mode dry-run
node .\sdks\workspace-agent-sdkgen.mjs --family open --mode apply
```

The generator command uses:

```text
--standard-profile sdkwork-v3
--api-prefix /agent/v3/api
--package-name @sdkwork/agents-sdk
```

The OpenAPI authority is complete and locally validated. The current
`sdkwork-v3` standard profile is limited to `app`, `backend`, and `im`
prefixes for direct sdkgen, so `/agent/v3/api` transport is derived from the
strict-profile app SDK source by `materialize-agent-open-sdk-from-app.mjs`.
The derivation strips app-only operations (`restore`, `agentEngines`,
`mcpServers`) so the open SDK surface matches the 27-operation open authority.

## Consume

Developer tooling, integrations, and local hosts should consume
`@sdkwork/agents-sdk` rather than calling `/agent/v3/api` with raw HTTP.

## SDKWork Documentation Contract

Domain: intelligence
Capability: agent-open-sdk
Package type: sdk-family
Status: standardized

### Public API

Public exports are declared in `specs/component.spec.json` under `contracts.publicExports`.

### Required SDK Surface

- `SdkworkAgentClient`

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
- `node sdks/sdkwork-agents-sdk/bin/verify-sdk.mjs`
- `node sdks/test/verify-agent-sdk-ownership-boundaries.test.mjs`
- `node scripts/check-agent-sdk-workspace.mjs`

### Owner And Status

Owner and lifecycle status are tracked in `specs/component.spec.json`.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=9d2453e7a199f222397a0f3f2ab8cb59f039665ad5f7982621f6fe71c146a5ad template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Agent Open API |
| SDK family | `sdkwork-agents-sdk` |
| SDK owner | `sdkwork-agents` |
| API authority | `sdkwork-agents-open-api` |
| Surface | `open-api` |
| API prefix | `/agent/v3/api` |
| Protocol | `http-openapi` |
| Auth | api-key |
| Primary client | `SdkworkAgentClient` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `ai.agents` | `list` | `GET /agent/v3/api/ai/agents` | api-key | `ai.agents.list` | List managed agents |
| `ai.agents` | `create` | `POST /agent/v3/api/ai/agents` | api-key | `ai.agents.create` | Create a managed agent |
| `ai.agents` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}` | api-key | `ai.agents.retrieve` | Retrieve one managed agent |
| `ai.agents` | `update` | `PATCH /agent/v3/api/ai/agents/{agentId}` | api-key | `ai.agents.update` | Update one managed agent |
| `ai.agents` | `delete` | `DELETE /agent/v3/api/ai/agents/{agentId}` | api-key | `ai.agents.delete` | Soft-delete one managed agent |
| `ai.agents.providerBindings` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/provider_bindings` | api-key | `ai.agents.providerBindings.list` | List provider bindings for one managed agent |
| `ai.agents.providerBindings` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/provider_bindings` | api-key | `ai.agents.providerBindings.create` | Create a provider binding for one managed agent |
| `ai.agents.providerBindings` | `activate` | `POST /agent/v3/api/ai/agents/{agentId}/provider_bindings/{bindingId}/activate` | api-key | `ai.agents.providerBindings.activate` | Activate one managed agent provider binding |
| `ai.agents.previewResponses` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/preview_responses` | api-key | `ai.agents.previewResponses.create` | Create a preview response for one managed agent |
| `ai.agents.promptOptimizations` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/prompt_optimizations` | api-key | `ai.agents.promptOptimizations.create` | Create a prompt optimization for one managed agent |
| `ai.agents.growth` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/growth` | api-key | `ai.agents.growth.retrieve` | Retrieve per-agent growth (pet-raising) state |
| `ai.agents.growth.interactions` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/growth/interactions` | api-key | `ai.agents.growth.interactions.create` | Apply a pet-raising interaction to per-agent growth |
| `ai.agents.sessions` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions` | api-key | `ai.agents.sessions.list` | List agent sessions for one managed agent |
| `ai.agents.sessions` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/sessions` | api-key | `ai.agents.sessions.create` | Create a agent session for one managed agent |
| `ai.agents.sessions` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}` | api-key | `ai.agents.sessions.retrieve` | Retrieve one agent session |
| `ai.agents.sessions` | `close` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/close` | api-key | `ai.agents.sessions.close` | Close one agent session |
| `ai.agents.sessionItems` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items` | api-key | `ai.agents.sessionItems.list` | List ordered items for one agent session |
| `ai.agents.sessionItems` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/items/{itemId}` | api-key | `ai.agents.sessionItems.retrieve` | Retrieve one agent session item |
| `ai.agents.turns` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | api-key | `ai.agents.turns.list` | List durable turns for one agent session |
| `ai.agents.turns` | `stream` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns` | api-key | `ai.agents.turns.stream` | Create one idempotent agent turn |
| `ai.agents.turns` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}` | api-key | `ai.agents.turns.retrieve` | Retrieve one durable agent turn |
| `ai.agents.turns` | `cancel` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/turns/{turnId}/cancel` | api-key | `ai.agents.turns.cancel` | Request cancellation of one agent turn |
| `ai.agents.interactions` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | api-key | `ai.agents.interactions.list` | List durable interactions for one agent session |
| `ai.agents.interactions` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions` | api-key | `ai.agents.interactions.create` | Create one durable typed or legacy agent interaction |
| `ai.agents.interactions` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}` | api-key | `ai.agents.interactions.retrieve` | Retrieve one durable agent interaction |
| `ai.agents.interactions` | `claim` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/claim` | api-key | `ai.agents.interactions.claim` | Claim one pending agent interaction for exclusive resolution |
| `ai.agents.interactions` | `approve` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/approve` | api-key | `ai.agents.interactions.approve` | Approve or reject one approval interaction |
| `ai.agents.interactions` | `answer` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/answer` | api-key | `ai.agents.interactions.answer` | Answer or reject one user-question interaction |
| `ai.agents.interactions` | `resolve` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/interactions/{interactionId}/resolve` | api-key | `ai.agents.interactions.resolve` | Resolve one typed agent interaction |
| `ai.agents.checkpoints` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | api-key | `ai.agents.checkpoints.list` | List resumable checkpoints for one agent session |
| `ai.agents.checkpoints` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints` | api-key | `ai.agents.checkpoints.create` | Create one bounded agent session checkpoint |
| `ai.agents.checkpoints` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}` | api-key | `ai.agents.checkpoints.retrieve` | Retrieve one agent session checkpoint |
| `ai.agents.checkpoints` | `restore` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/restore` | api-key | `ai.agents.checkpoints.restore` | Restore one resumable agent session checkpoint |
| `ai.agents.checkpoints` | `invalidate` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/checkpoints/{checkpointId}/invalidate` | api-key | `ai.agents.checkpoints.invalidate` | Invalidate one agent session checkpoint |
| `ai.agents.sessionRuntimeBindings` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | api-key | `ai.agents.sessionRuntimeBindings.list` | List runtime bindings for one agent session |
| `ai.agents.sessionRuntimeBindings` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings` | api-key | `ai.agents.sessionRuntimeBindings.create` | Create the current runtime binding for one agent session |
| `ai.agents.sessionRuntimeBindings` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | api-key | `ai.agents.sessionRuntimeBindings.retrieve` | Retrieve one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `update` | `PATCH /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}` | api-key | `ai.agents.sessionRuntimeBindings.update` | Update one agent session runtime binding |
| `ai.agents.sessionRuntimeBindings` | `activate` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/activate` | api-key | `ai.agents.sessionRuntimeBindings.activate` | Activate one agent session runtime binding as current |
| `ai.agents.sessionRuntimeBindings` | `deactivate` | `POST /agent/v3/api/ai/agents/{agentId}/sessions/{sessionId}/runtime_bindings/{runtimeBindingId}/deactivate` | api-key | `ai.agents.sessionRuntimeBindings.deactivate` | Deactivate one agent session runtime binding |
| `ai.agents.tasks` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/tasks` | api-key | `ai.agents.tasks.list` | List scheduled tasks for one managed agent |
| `ai.agents.tasks` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/tasks` | api-key | `ai.agents.tasks.create` | Create a scheduled task for one managed agent |
| `ai.agents.tasks` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}` | api-key | `ai.agents.tasks.retrieve` | Retrieve one scheduled task |
| `ai.agents.tasks` | `update` | `PUT /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}` | api-key | `ai.agents.tasks.update` | Replace one scheduled task definition and execution policy |
| `ai.agents.tasks` | `pause` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/pause` | api-key | `ai.agents.tasks.pause` | Pause future materialization for one scheduled task |
| `ai.agents.tasks` | `resume` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/resume` | api-key | `ai.agents.tasks.resume` | Resume future materialization for one paused scheduled task |
| `ai.agents.tasks` | `cancel` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/cancel` | api-key | `ai.agents.tasks.cancel` | Cancel one scheduled task |
| `ai.agents.tasks` | `execute` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/execute` | api-key | `ai.agents.tasks.execute` | Materialize one idempotent manual Run for an active scheduled task |
| `ai.agents.taskRuns` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs` | api-key | `ai.agents.taskRuns.list` | List Runs for one scheduled task using opaque keyset pagination |
| `ai.agents.taskRuns` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}` | api-key | `ai.agents.taskRuns.retrieve` | Retrieve one scheduled task Run |
| `ai.agents.taskRuns` | `retry` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/retry` | api-key | `ai.agents.taskRuns.retry` | Create an idempotent business retry Run from a terminal Run |
| `ai.agents.taskRuns` | `cancel` | `POST /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/cancel` | api-key | `ai.agents.taskRuns.cancel` | Cancel a pending Run or request cancellation and reconciliation for an active Run |
| `ai.agents.taskRunAttempts` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/tasks/{taskId}/runs/{runId}/attempts` | api-key | `ai.agents.taskRunAttempts.list` | List execution Attempts for one scheduled task Run |
| `ai.agents.compositionSlots` | `list` | `GET /agent/v3/api/ai/agents/{agentId}/composition_slots` | api-key | `ai.agents.compositionSlots.list` | List composition slots for one managed agent |
| `ai.agents.compositionSlots` | `create` | `POST /agent/v3/api/ai/agents/{agentId}/composition_slots` | api-key | `ai.agents.compositionSlots.create` | Create a composition slot for one managed agent |
| `ai.agents.compositionSlots` | `retrieve` | `GET /agent/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | api-key | `ai.agents.compositionSlots.retrieve` | Retrieve one managed agent composition slot |
| `ai.agents.compositionSlots` | `update` | `PATCH /agent/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | api-key | `ai.agents.compositionSlots.update` | Update one managed agent composition slot |
| `ai.agents.compositionSlots` | `delete` | `DELETE /agent/v3/api/ai/agents/{agentId}/composition_slots/{slotId}` | api-key | `ai.agents.compositionSlots.delete` | Delete one managed agent composition slot |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/agents-sdk` | `npm install @sdkwork/agents-sdk` | `sdkwork-agents-sdk-typescript` | materialized |

### Dependency SDKs

No dependency SDKs declared (`sdkDependencies: []`).

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [agents-sdk-integration/SKILL.md](skills/agents-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-agents-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
