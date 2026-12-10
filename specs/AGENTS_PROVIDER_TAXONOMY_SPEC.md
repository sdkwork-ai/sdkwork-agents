# SDKWork Agents Provider Taxonomy Specification

- Version: `1.1.0`
- Status: active
- Domain: `intelligence`
- Capability: `agents`
- Owner: `agents-platform`
- Related:
  - [`../../sdkwork-kernel/specs/AGENT_PROVIDER_INTEGRATION_SPEC.md`](../../sdkwork-kernel/specs/AGENT_PROVIDER_INTEGRATION_SPEC.md)
  - [`AGENTS_KERNEL_BOUNDARY_SPEC.md`](./AGENTS_KERNEL_BOUNDARY_SPEC.md)

## 1. Purpose

This specification defines stable provider-family vocabulary. Kernel implements
provider mechanisms; Agents owns managed-agent policy, durable execution and
public APIs; product applications consume Agents.

## 2. Provider Family Tiers

| Tier | Family | Description | Examples |
| --- | --- | --- | --- |
| T1 | Code agents | IDE and CLI coding engines with an official SDK or typed protocol | Codex, Claude Code, Gemini CLI, OpenCode |
| T2 | Autonomous agents | Self-directed engines with tool and MCP loops | OpenClaw, Hermes Agent |
| T3 | Framework agents | In-process frameworks exposed through kernel plugins | Rig |
| T4 | Orchestration frameworks | Manifest-selected frameworks enabled only by an approved provider binding | LangGraph, CrewAI, AutoGen, Semantic Kernel, OpenAI Agents |

Tier describes integration and conformance policy. It does not create a second
session, turn or persistence model.

## 3. Kernel Provider Matrix

| Engine key | Kernel provider crate | Binding id | Integration | Default catalog |
| --- | --- | --- | --- | --- |
| `codex` | `sdkwork-agent-provider-codex` | `binding.codex` | official SDK / typed native adapter | yes |
| `claude-code` | `sdkwork-agent-provider-claude-code` | `binding.claude-code` | official SDK | yes |
| `gemini` | `sdkwork-agent-provider-gemini-cli` | `binding.gemini-cli` | official CLI/SDK adapter | yes |
| `opencode` | `sdkwork-agent-provider-opencode` | `binding.opencode` | official SDK and OpenAPI adapter | yes |
| `openclaw` | `sdkwork-agent-provider-openclaw` | `binding.openclaw` | plugin binding | opt-in |
| `hermes` | `sdkwork-agent-provider-hermes` | `binding.hermes` | plugin binding | opt-in |
| `rig` | `sdkwork-agent-provider-rig` | provider manifest binding | Rust crate plugin | manifest-selected |

The app catalog endpoint is `GET /app/v3/api/ai/agent_engines`. Catalog entries
are runtime capabilities, not copied provider configuration.

Hosted conversation agents default to the Rig family (`rig-rust` implementation,
`provider.rig.rust`). Local-execution agents declare the `harness` family with an
engine name and the `harness.agent.runtime.v1` protocol; the archive they install
is described by `manifest.distribution`. See
[`AGENTS_AGENT_KIND_AND_RUNTIME_SPEC.md`](./AGENTS_AGENT_KIND_AND_RUNTIME_SPEC.md).

## 4. Capability Ownership

| Capability | Runtime authority | Agents integration |
| --- | --- | --- |
| Model invocation and streaming | kernel model provider SPI | `AgentTurn` execution |
| Tool invocation | kernel tool provider SPI | typed session items |
| MCP execution | kernel MCP provider SPI and `sdkwork-mcp` | stable composition reference |
| Memory context | kernel context SPI and `sdkwork-memory` | stable composition reference |
| Knowledge | kernel knowledge SPI and `sdkwork-knowledgebase` | stable composition reference |
| Skills | kernel skill SPI and `sdkwork-skills` | stable skill/version reference |
| Approval and user question | kernel/provider callback plus Agents command | `AgentInteraction` |
| Durable product history | Agents | Session, Turn and SessionItem aggregate |

Independent modules own their entities, APIs and tables. Agents stores bounded
references and orchestration policy only.

## 5. Product Model Mapping

| Product concept | Agents authority |
| --- | --- |
| Managed definition | `Agent` and provider bindings |
| Reusable orchestration context | `AgentProject` |
| Durable execution context | `AgentSession` |
| Idempotent invocation | `AgentTurn` |
| Ordered input/output/tool/artifact fact | `AgentSessionItem` |
| Human pause and resolution | `AgentInteraction` |
| Scheduled command | `AgentTask` |

Provider Session identifiers remain inside runtime bindings, turns, checkpoints
or interactions as opaque values.

## 6. Implementation Type

`ai_agent.implementation_type` may select `sdkwork-native`, `rig-rust`,
`openai-agents`, `langchain`, `langgraph`, `crewai`, `autogen`,
`semantic-kernel` or `custom`. A value is executable only when an approved
provider manifest and conformance-tested binding are registered. Unknown or
unavailable bindings fail closed.

## 7. Integration Policy

1. Use the official SDK or typed protocol when one exists.
2. Do not add a raw HTTP bypass for a missing provider binding.
3. Product apps use the Agents App SDK for projects, sessions, turns, session
   items, interactions and catalogs.
4. Provider adapters do not own product authorization, product persistence or
   public Agents resource identities.
5. Skill package identity, installation and content remain owned by
   `sdkwork-skills`; Agents stores stable references only.

## 8. Built-in MCP Toolkit Contract (turn tool-calling loop)

Chat agents execute model-driven tool calls inside the durable Turn loop
(`sdkwork-intelligence-agents-service`, cloudrouter-account-pool executor):

- **Default toolkit.** Every chat agent receives the curated chat default set
  (`mcp__generations__image.create|retrieve`, `video.create|retrieve`,
  `video.avatar`, `video.motion`, `music.create|retrieve`, `speech.create`,
  `audio.transcribe`, `audio.translate`, `sound-effect.generate`) by default;
  no composition configuration is required. Every modality the generations
  app-api serves — image, video (including digital-human and motion mimicry),
  music, speech, sound effects, transcription, and translation — therefore
  travels through the same transport (the composition root's in-process
  dispatcher when mounted, the shared service registry otherwise) and carries
  the caller's dual tokens. The gateway mirror media family (`image.*` /
  `video.*` / `audio.*` vendor task namespaces) stays out of the chat default
  set because its task ids live in vendor namespaces disjoint from generation
  ids; the full built-in union remains available for explicit opt-in through
  an enabled `slotKind: tool` slot (see Configuration). The canonical chat
  system prompt (`chat_agent_prompt::canonical_system_prompt`) references
  exactly the curated ids and is normalized server-side for
  `agent.chat.default` when a turn request omits a prompt or carries a
  retired client boilerplate.
- **Model-visible names equal dispatch ids.** Tools are advertised with their
  namespaced ids (`mcp__<server>__<tool>`, `sound-effect.generate`, ...) so a
  model echo round-trips without a lookup table. Unknown tools fail closed.
- **Loop bounds.** At most 8 completion rounds per turn; tool calls execute
  serially (`parallel_tool_calls: false`); tool results are length-capped
  (`MAX_TOOL_RESULT_CONTENT_CHARS`) before being fed back.
- **Tool namespaces.** `mcp__generations__*` executes on the federated
  generations app API with the caller's dual tokens (tenant scope resolves
  server-side); the media family executes synchronously through the
  cloudrouter gateway; `mcp__<server>__<tool>` (user-registered servers)
  executes over **MCP Streamable HTTP** (MCP 2025-03-26): an `initialize`
  handshake cached per `(endpoint, credential fingerprint)`, the negotiated
  `MCP-Protocol-Version` echoed on later requests, `Mcp-Session-Id` carried on
  every call after the handshake, `Accept: application/json,
  text/event-stream` with both JSON and SSE response parsing, and one
  re-handshake when the server reports the session gone. Connections resolve
  per turn from the agent's `slotKind: mcp` composition-slot policy
  (`endpointUrl`, `authType`, `secretRef`, `timeoutMs`, `tools`,
  `allowedTools`/`deniedTools`); secret material resolves from
  `SDKWORK_AGENTS_MCP_SECRET__<REF>` environment variables at call time and
  unresolved credentials fail the call closed. Endpoints pass the shared
  outbound SSRF guard (a self-hosted private-network MCP server requires the
  explicit `SDKWORK_AGENTS_MCP_ALLOW_PRIVATE_NETWORK=true` opt-in), redirects
  are never followed, responses are capped at 16 MiB, and non-text result
  blocks keep their URI (binary blocks are summarized by MIME type instead of
  injecting base64). The authoritative MCP server registry remains
  `sdkwork-mcp`; agents slots carry the resolved orchestration snapshot only.
- **Approval.** `requires_approval` tools are never executed inline. The turn
  loop suspends the call (`approval_required` back to the model so it asks the
  user in conversation), records an `approval` interaction carrying the tool
  id and call id, and completes the turn. Resolving the interaction grants
  **exactly the next execution** of that tool in the session
  (`pending_tool_approval_grants`): the next turn clears the descriptor's
  `requires_approval` for that tool, and the grant is marked consumed
  (`resolution_json.consumedAt`) once the tool actually succeeds. Approval-gated
  MCP tools stay bindable; no `requiresApproval` rejection exists at slot write
  time. The chat surface approval card that resolves the interaction is the
  remaining UI piece.
- **Configuration.** `slotKind: tool` (enabled=false) trims default tools and
  keeps a trimmed built-in tool trimmed even when the same id is opt-in
  elsewhere; `slotKind: tool` (enabled=true) opts an agent back into a
  built-in tool outside its curated default set (resolved against the full
  built-in union, unknown ids skipped); `slotKind: mcp` (enabled=true)
  expands a bound server's tools from its policy; `slotKind: skill`
  contributes an instructions section to the assembled system prompt (the
  request-level `systemPrompt` still wins, normalized for
  `agent.chat.default` per the Default toolkit bullet).
  `GET /app/v3/api/ai/agents/{agentId}/toolkit` exposes the effective
  toolkit. A broken or endpoint-less slot policy is skipped, never failing
  the turn.

## 9. Verification

```powershell
cargo test -p sdkwork-agents-runtime-facade
cargo check -p sdkwork-agents-kernel-bridge
pnpm check:architecture-alignment
```
