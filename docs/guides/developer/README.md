# Developer Guide

Local setup and verification for the Agents application root.

## Prerequisites

- Rust stable toolchain
- Node.js 22 + pnpm 10 (see root `package.json` `packageManager`)
- Sibling checkouts: `sdkwork-kernel`, `sdkwork-specs`, `sdkwork-web-framework`, `sdkwork-database`, `sdkwork-utils`, `sdkwork-app-topology`

## Install

```powershell
cd sdkwork-agents
pnpm install
```

## Verification (required before merge)

```powershell
pnpm verify
```

`pnpm verify` runs:

1. `pnpm check` - composition, component ports, frontend, permissions, Rust backend, API envelope, operation patterns, route collisions, pagination, SDK imports, apps index, deploy, docs, workflow standards, topology, database
2. `pnpm workflow:build-agents-app-sdk` — generated TypeScript dist matches OpenAPI
3. `cargo build --workspace`
4. Rust workspace tests (`cargo test --workspace --all-features`, HTTP + Postgres contract suites)
5. `pnpm --filter @sdkwork/agents-mini-program build` — mini-program runtime bundle
6. `pnpm check:contracts` - platform integration, database framework, root quality gates, Open SDK surface, mini-program runtime
7. PC / H5 / mini-program TypeScript typecheck
8. PC agent contracts — scope, management profile, chat service, e2e flow (create → chat)

Full staging/production checklist: [runbooks/pre-launch-verification.md](../../runbooks/pre-launch-verification.md).

Narrow checks:

```powershell
pnpm check
pnpm check:api-operation-patterns
pnpm check:route-path-collisions
pnpm check:pagination
pnpm check:app-sdk-consumer-imports
pnpm topology:validate
pnpm db:validate
pnpm workflow:typecheck-client-surfaces
pnpm --filter @sdkwork/agents-pc test:agent-contracts
```

## Client surfaces

```powershell
pnpm start:desktop          # PC Vite dev
pnpm start:browser          # H5 Vite dev
pnpm start:mini-program     # WeChat mini program build/watch
pnpm smoke:live             # gateway health + metrics (requires pnpm dev)
pnpm workflow:build-client-surfaces
```

After changing PC `*-core` SDK or session modules, sync H5:

```powershell
pnpm workflow:sync-agent-h5-from-pc
```

## Online API debugging (`pnpm prod`)

`pnpm prod` runs a live-reloading local renderer against the **deployed**
production API instead of a local gateway. It is the governed development
surface of `PNPM_SCRIPT_SPEC.md` §3.1: deployment profile `cloud`, environment
`production`, client-only, no local database, gateway, worker, or migration.

```powershell
pnpm prod                                        # PC renderer on http://127.0.0.1:5324
pnpm prod -- --architecture h5                   # H5 renderer on http://127.0.0.1:5325
pnpm prod -- --architecture all                  # both renderers
pnpm prod -- --api-origin https://api.birdcoder.com
pnpm prod -- --browser-api-origin https://api.birdcoder.com
pnpm prod -- --port 5324
pnpm prod -- --dry-run                           # print the resolved plan only
pnpm stop                                        # reclaim the session
```

| Option | Meaning |
| --- | --- |
| `--architecture pc\|h5\|all` | browser surface to start (default `pc`); `--client-architecture` is an accepted alias |
| `--api-origin <origin>` | confirms the fan-out edge; it must be one the `cloud.production` topology profile declares, otherwise the command fails closed |
| `--browser-api-origin <origin>` | explicit cross-origin exception: the renderer calls the edge directly instead of through the dev server |
| `--port <port>` | renderer port override; valid only with a single surface |
| `--dry-run` | print the resolved plan (edge, mode, ports) without starting Vite |
| `--allow-unreachable` | start the renderer even when `<edge>/healthz` does not answer |

Declared surface, in `etc/topology/overrides/cloud.production.env`:

- `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET` — default fan-out edge (`https://api.birdcoder.com`)
- `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS` — allow-list `--api-origin` / `--browser-api-origin` may confirm
- `SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT` / `SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT` — renderer ports

Behavior:

- **Same-origin fan-out (default).** The renderer document stays on
  `http://127.0.0.1:<port>` and every agent API prefix (`/app/v3/api`,
  `/backend/v3/api`, `/agent/v3/api`, `/gateway/v3/api`, health endpoints) is
  proxied server-side to the selected edge. No deployed CORS allow-list change is
  needed.
- **Cross-origin exception (`--browser-api-origin`).** The browser calls the edge
  directly. The deployed gateway must then allow the local renderer origin,
  otherwise every API call fails preflight; the runner prints a warning.
- **Credential.** Every surface initializes the selected profile's committed
  public application access token (`SDKWORK_ACCESS_TOKEN`,
  `token_class:application`): PC/H5 through
  `createSdkworkPublicApplicationAccessTokenVitePlugin`, the mini program through
  its generated runtime env, and Flutter through
  `--dart-define-from-file=env/sdkwork.cloud.production.json`. It is SaaS
  isolation material, not a session credential (`APP_ACCESS_TOKEN_SPEC.md`), so
  credential entry can dispatch; you then sign in interactively against the
  online IAM and the session tokens replace it.
- **Fail closed.** An unavailable `<edge>/healthz` aborts startup (unless
  `--allow-unreachable`), and an origin outside the declared set is rejected. The
  dev surface never repoints a build or deploy profile.

## SDK boundary

Generated app SDKs (`@sdkwork/agents-app-sdk`, `@sdkwork/knowledgebase-app-sdk`) are consumed only from `*-core/sdk` exports. Capability packages (`*-agents`) must not declare `@sdkwork/agents-app-sdk` directly. See [specs/README.md](../../specs/README.md).

## Canon

- [TECH_ARCHITECTURE.md](../../architecture/tech/TECH_ARCHITECTURE.md)
- [TECH-api-specification.md](../../architecture/tech/TECH-api-specification.md)
- [specs/README.md](../../specs/README.md)
