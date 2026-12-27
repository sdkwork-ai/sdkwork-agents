# Agents Agent Kind And Runtime Specification

- Version: `1.1.0`
- Status: active
- Domain: `intelligence`
- Capability: `agents`
- Owner: `agents-platform`
- Related:
  - [`AGENTS_PROVIDER_TAXONOMY_SPEC.md`](./AGENTS_PROVIDER_TAXONOMY_SPEC.md)
  - [`AGENTS_DOMAIN_SPEC.md`](./AGENTS_DOMAIN_SPEC.md)

## 1. Purpose

This specification defines the two delivery shapes of a managed agent — a
hosted **conversation** agent and a locally installed **local-execution** agent —
the runtime descriptor each one carries, the professional category taxonomy that
classifies them, and the manifest fields the owning modules project into indexed
columns.

The catalog, the console creation flow, the admin surface, and the seed verifier
all consume this contract instead of inventing per-surface fields.

## 2. Agent Kinds

| Kind | Delivery | Execution | Editor |
| --- | --- | --- | --- |
| `conversation` | Managed catalog record | Managed runtime (RIG by default) | Full editor (`/console/agents/editor/<id>`) |
| `local-execution` | Zip archive the user installs | Local Harness runtime | Full editor + local package version panel |

`agent_kind` is not `implementation_kind`. Kind is the user-facing delivery
shape; implementation kind is how the platform integrates the engine.

Creation flow:

1. The host opens one basic-information dialog (name, description, avatar,
   professional category, kind).
2. `local-execution` continues to the archive upload step. The archive is
   stored in Drive and parsed through the local expert package contract (§4.1);
   the parsed attributes are persisted on the agent record, and the flow then
   enters the same single agent editor page as a conversation agent.
3. `conversation` continues directly to the single agent editor page, which
   owns prompt, model, knowledge, memory, skill, MCP, voice, and publishing.

The flow is a reusable component (`@sdkwork/agents-pc-agents/editor`) so the
console, the admin surface, and the standalone app mount the same steps.

## 3. Runtime Descriptor

Every agent manifest carries `runtime`:

```json
{
  "family": "rig",
  "engine": "rig",
  "implementation_kind": "typed-local-provider",
  "implementation_type": "rig-rust",
  "provider_id": "provider.rig.rust",
  "capabilities": ["model.chat", "tool.invoke"]
}
```

Rules:

1. Hosted conversation agents default to `family: "rig"` and
   `implementation_type: "rig-rust"`. A catalog entry that omits a runtime is
   normalized to this default.
2. Local-execution agents use `family: "harness"`, declare the protocol
   `harness.agent.runtime.v1`, and name the executable engine
   (`openclaw`, `workbuddy`, `codex`, `claude-code`, `gemini-cli`, `opencode`,
   `hermes`). `provider_id` is `provider.harness.local`.
3. A runtime whose provider manifest is not registered fails closed at execution
   time. The catalog never claims an executable provider that is not
   conformant.
4. `runtime.engine` is the concrete product; `runtime.family` is the integration
   model. Never overload one with the other.

## 4. Archive Distribution

A local-execution agent manifest carries `distribution`:

```json
{
  "kind": "archive",
  "format": "zip",
  "archiveRef": "archive.sdkwork.openclaw",
  "version": "1.0.0",
  "entrypoint": "openclaw/manifest.json",
  "installMode": "extract",
  "checksum": null
}
```

- `archiveRef` is a catalog package reference. The Harness package registry
  resolves it to a downloadable archive; the repository never commits binaries.
- `entrypoint` names the manifest inside the extracted archive.
- `version` is required and identifies the package release (semantic version
  preferred, for example `1.2.0`). Upgrading a local expert changes this value
  together with the Drive locator and checksum.
- `installMode` is `extract`; installers must extract into an isolated directory
  and refuse path traversal.
- `checksum` is `null` in the catalog seed. When a user uploads or upgrades an
  archive the console computes SHA-256 in the browser and replaces the
  descriptor with the Drive locator (`driveUri`, `fileName`, `sizeBytes`,
  `checksum`, `version`, `entrypoint`). A non-empty checksum must be 64 hex
  characters.
- Uploaded archives use the declared upload purpose `agent.package_archive`
  (`agent-package`), Drive upload profile `archive`, retention `long_term`, and a
  maximum size of 512 MiB. The renamed archive is stored in Drive; the agent
  manifest keeps only the locator, integrity evidence, and archive identity.

### 4.1 Local Expert Package Contract (`sdkwork.expert-package.v1`)

A local expert ZIP archive is both an executable Harness package and the
editable definition of the expert. The console reads it without extracting
files; the desktop installer extracts it into an isolated version directory.

Archive rules:

1. The archive is a ZIP of at most 512 MiB with at most 2,000 regular files,
   64 MiB total inflated content, and 8 MiB per file. Encrypted and ZIP64
   archives are refused. Absolute paths, `..` segments, backslashes, NUL bytes
   and duplicate entries are refused before any entry is read.
2. `manifest.distribution.entrypoint` names the package manifest inside the
   archive (for example `openclaw/manifest.json`). A single wrapping directory
   is tolerated. If the entrypoint is absent, the console reports a warning and
   still reads a root `manifest.json`/`expert.json` and the instruction files.
3. The entrypoint manifest is a JSON object carrying `version` (or
   `packageVersion`) and any subset of the agent attributes below. Flat fields
   and a nested `agent` or `expert` object are both accepted.
4. Instructions come from the manifest (`systemPrompt`, `instructions`,
   `prompt`, `persona`), a declared `instructionsFile`, or the first non-empty
   sibling instruction file among `INSTRUCTIONS.md`, `SYSTEM_PROMPT.md`,
   `PROMPT.md`, `AGENTS.md`, `PERSONA.md` (case variants included).

Attribute mapping onto the agent record:

| Package field | Persisted field |
| --- | --- |
| `version` | `manifest.distribution.version` and `manifest.expert_package.version` |
| `name`, `description`, `emoji`, `avatar` | `displayName`, `description`, `manifest.expert.emoji`, `managementProfile.avatar` |
| `division` / `divisionCode` / `category_code` | `manifest.expert.division_code` and `category_code` (`expert-<division>`) |
| instructions | `managementProfile.systemPrompt` |
| `model`, `temperature` | `managementProfile.model`, `managementProfile.temperature` |
| `memory.enabled`, `memory.spaceId` | `managementProfile.memoryEnabled` + memory composition slot |
| `knowledgeBaseIds`, `knowledgeTopK`, `knowledgeMinScore` | `managementProfile.knowledgeBaseIds` + knowledge composition slots and `policyJson` |
| `toolIds`, `skillIds`, `mcpServerKeys` | `managementProfile.toolIds` / `skillIds` and tool/skill/mcp composition slots; `mcpServerKeys` also on `managementProfile` |
| `voiceIds` | `managementProfile.voiceIds` |
| `welcomeMessage`, `suggestedPrompts` | `managementProfile.welcomeMessage`, `managementProfile.suggestedPrompts` |
| `debugMode`, `jsonMode` | `managementProfile.debugMode`, `managementProfile.jsonMode` |
| `executionRoute` | `managementProfile.executionRoute` (`host` for local experts) |
| `allowedRoleCodes` | `ai_agent.allowed_role_codes` |
| `advanced` (`webSearch`, `vectorMemory`, `longTermMemory`, `showSuggestedPrompts`, `maxTokens`) | `manifest.enterprise_admin` |

The parsed package keeps a bounded `manifest.expert_package` summary
(`schemaVersion`, `version`, `entrypoint`, `instructionsFile`) beside the
distribution descriptor. Composition slots are derived from the same config the
editor saves, so a later editor save keeps every package-derived attachment.

### 4.2 Package Version History

Every update that changes a local-execution agent's `manifest.distribution`
automatically appends an immutable `ai_agent_version` row (`version.pkg.<token>.<n>`)
with `activatedAt` set to the update timestamp. The `agents.versions.list`,
`retrieve`, and `activate` app APIs therefore expose local package versions and
rollback without a parallel package table. Desktop clients compare the active
agent's distribution version with their installed versions, download the
matching archive through Drive, verify `checksum`, and keep prior versions on
disk for rollback.

## 5. Professional Category Taxonomy

`ai_agent_category` is seeded from `AGENT_CATEGORY_TREE` in the catalog source.
The taxonomy has two levels:

| Level | Assignable | Example |
| --- | --- | --- |
| Domain (parent) | no | `technology` 技术与工程 |
| Specialty (leaf) | yes | `engineering` 工程技术 |

Rules:

1. Nine professional domains and twenty-five specialties are seeded for
   `tenant_id=100001`, `organization_id=0`.
2. Every agent references exactly one leaf through `manifest.category_code` (and
   the management profile `categoryId`).
3. Parents never carry agents; filtering by a domain is an aggregate query over
   its leaves.
4. Codes are stable and locale-neutral; display names and descriptions are
   localized by the locale seed.
5. The previous single-level category names are preserved as leaf codes wherever
   they already existed (`engineering`, `legal`, `travel`, ...), except education,
   which is split into `education-k12`, `education-higher`, and
   `education-training`.

## 6. Database Projection

The manifest is the authored authority. `ai_agent` exposes five STORED generated
columns so list filters, drift checks, and analytics never depend on a second
write path:

| Column | Source | Default |
| --- | --- | --- |
| `agent_kind` | `manifest.agent_kind` | `conversation` |
| `runtime_family` | `manifest.runtime.family`, else `rig` when `implementation_type = rig-rust` | `NULL` |
| `category_code` | `manifest.category_code` | `NULL` |
| `distribution_kind` | `manifest.distribution.kind` | `manifest` |
| `distribution_json` | `manifest.distribution` | `NULL` |

Writers must not insert or update these columns directly; PostgreSQL rejects
that. Update the manifest and the projection follows in the same statement.
A manifest without a runtime descriptor is never labeled `rig` unless its
implementation type is `rig-rust`.

The API round-trips the authored manifest. `create`, `update`, `retrieve`,
`list`, and version responses carry `agent_kind`, `runtime`, `distribution`,
`category_code`, and any other authored key verbatim; the kernel manifest is a
lossy projection and MUST NOT be the only thing persisted. Rebuilding
`manifest_json` from the projection alone would relabel a `local-execution`
agent as `conversation` and erase its archive locator on the next write, so the
service persists the non-kernel keys alongside the projection.

Migration: `database/migrations/postgres/0006_agent_kind_runtime_and_category`,
the `0007_agent_runtime_family_from_implementation` correction, and
`0008_agent_kind_distribution_constraints` (local agents require a bounded zip
archive and the harness protocol; conversation agents reject an archive).

## 7. Catalog Initialization

The seeded system catalog contains:

- 64 conversation agents across twelve historical business domains, all
  professional leaves in the modern taxonomy, all defaulting to RIG;
- 7 local-execution agents: OpenClaw, WorkBuddy, Codex CLI, Claude Code, Gemini
  CLI, OpenCode, and Hermes;
- 34 category rows (9 domains + 25 specialties).

Seeded local agents carry identity, version, category, runtime, and the
catalog archive distribution only because they are installable packages without
a tenant-authored definition. A tenant-created or uploaded local expert may
carry the full configuration parsed from its package and edited in the console
(instructions, memory, knowledge bases, skills, tools, MCP servers, voice,
welcome message, starter prompts, advanced policy), persisted on the managed
agent record exactly like a conversation expert while the Harness runtime
continues to execute the extracted archive locally.

## 8. Verification

```powershell
node scripts/verify-agent-catalog.mjs
node --test tests/contract/agent-catalog.contract.test.mjs
pnpm db:migrate
pnpm db:seed
pnpm db:drift:check
node ../tmp-.../agent_catalog_checks.sql  # live SQL verification
```
