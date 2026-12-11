# Browser Access Contract

Browser development entries, same-origin API fan-out, and deployed-environment
access boundaries for `sdkwork-agents`.

Authorities: `PNPM_SCRIPT_SPEC.md` §3.1 (`prod`), `APP_RUNTIME_ENV_SPEC.md`,
`SOURCE_CONFIG_SPEC.md`, `FRONTEND_SPEC.md`. The machine contract is
[topology.spec.json](../specs/topology.spec.json); the online surface carriers are
in [etc/topology/overrides/cloud.production.env](../etc/topology/overrides/cloud.production.env).

This document is the browser face of the online dev capability defined by
[`APP_ONLINE_DEV_SPEC.md`](../../sdkwork-specs/APP_ONLINE_DEV_SPEC.md). The full
runtime-target matrix — mini program, Flutter, and the manual HarmonyOS path —
is covered by [online-dev-contract.md](online-dev-contract.md).

## Development entries

| Command | Profile | Browser address | API target |
| --- | --- | --- | --- |
| `pnpm dev` | `standalone.development` | PC renderer on `SDKWORK_AGENTS_PC_DEV_PORT` (default `http://127.0.0.1:5195`) | loopback application gateway, default `http://127.0.0.1:8095` |
| `pnpm dev:cloud` | `cloud.development` | PC renderer on `SDKWORK_AGENTS_PC_DEV_PORT` | the `cloud.development` bases resolved from the topology profile for that run; no local API, gateway, or database process |
| `pnpm prod` | `cloud.production` | PC renderer on `http://127.0.0.1:5324`, H5 renderer on `http://127.0.0.1:5325` | cloud style: the client API base is the declared edge, default `https://api.birdcoder.com`; the deployed edge must allow the renderer origin in its local debug CORS allow-list |

`pnpm prod` is the single governed development surface for a deployed
environment. It starts only the selected Vite renderer(s): no local API gateway,
worker, database, migration, seed, build, package, or deployment step runs, and
nothing is written to a deployable profile.

```bash
pnpm prod                          # PC renderer (default)
pnpm prod -- --architecture h5     # H5 renderer
pnpm prod -- --architecture pc,h5  # PC and H5
pnpm prod -- --architecture browser # both browser renderers
pnpm prod -- --architecture all    # every automated surface (PC, H5, mini program, Flutter)
pnpm prod -- --architecture mini-program   # generated runtime env + devtools
pnpm prod -- --architecture flutter --device windows
pnpm prod -- --api-origin https://api.birdcoder.com
pnpm prod -- --browser-api-origin https://api.birdcoder.com
pnpm prod -- --same-origin-fanout   # explicit fallback when the edge cannot allow the origin
pnpm prod -- --port 5324
pnpm prod -- --dry-run
pnpm stop
```

## Declared surface

The `cloud.production` topology profile is the only authority for the local
surface, and every value there is a development carrier that no build or deploy
artifact consumes:

| Key | Meaning |
| --- | --- |
| `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET` | online edge (`https://api.birdcoder.com`); browser API base by default, dev-server proxy target in fallback mode |
| `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS` | allow-list `--api-origin` / `--browser-api-origin` may confirm |
| `SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT` | PC renderer port (`5324`) |
| `SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT` | H5 renderer port (`5325`) |

`--api-origin` states the edge on the command line; it never introduces a second
authority. The value must be an existing entry of the declared allow-list,
otherwise startup fails before a renderer binds. It only affects the server-side
proxy target: the browser-visible bases are unchanged.

## API transport

By default the browser uses the declared edge as its API base
(`https://api.birdcoder.com/app/v3/api` …), exactly like the deployed cloud
client; API requests are cross-origin from the local renderer origin. The
deployed edge must therefore allow `http://127.0.0.1:5324` /
`http://127.0.0.1:5325` (and the `localhost` forms) in
`GATEWAY_CORS_LOCAL_DEBUG_ORIGINS` or the admin-managed CORS policy.

`--same-origin-fanout` is the explicit fallback. It keeps the renderer origin as
the document base and the Vite dev server forwards the agent API prefixes —
`/app/v3/api`, `/backend/v3/api`, `/agent/v3/api`, `/gateway/v3/api`, plus
`/healthz`, `/livez`, and `/readyz` — to the selected edge with their paths
preserved, so no deployed CORS widening is needed. The selected edge and the
lifecycle identity are identical in both modes.

The proxy table is shared by both surfaces (`tools/dev-server-config.mjs`). With
no `SDKWORK_DEV_API_PROXY_TARGET` override it keeps the historical `pnpm dev`
target, `http://127.0.0.1:8095`.

## Explicit cross-origin exception

```bash
pnpm prod -- --browser-api-origin https://api.birdcoder.com
```

This switches the browser bases to the edge itself (requests then look like
`https://api.birdcoder.com/app/v3/api/...`) instead of using the dev-server
fan-out. It is an explicit exception to `PNPM_SCRIPT_SPEC.md` §3.1:

- the value follows the same rule as `--api-origin` (domain-only HTTPS origin from
  the declared allow-list), and only the `cloud.production` dev surface accepts it;
- the deployed gateway must allow the local renderer origins in its CORS
  allow-list, otherwise every API call fails preflight;
- the runner prints a warning at startup instead of presenting the mode as
  equivalent.

## Credential model

Every renderer initializes the selected profile's committed public application
access token (`SDKWORK_ACCESS_TOKEN`, `token_class:application`) from its
per-scope env file, as required by `IAM_CREDENTIAL_ENTRY_SPEC.md` §4. The Vite
roots use `createSdkworkPublicApplicationAccessTokenVitePlugin`, which runs on
both `serve` and `build`, so `pnpm prod` boots with the `Access-Token` that
credential entry needs instead of failing before dispatch with
`access-token-only request requires Access-Token before request dispatch`.

The token is SaaS isolation material, not a secret (`APP_ACCESS_TOKEN_SPEC.md`
§1): it opens only the credential-entry bootstrap route and never authorizes
protected business operations. The development-only user-private bootstrap
handoff and every session credential stay out of this surface and every
production browser artifact; after login the session tokens replace the public
token in the TokenManager, and the operator signs in interactively against the
online IAM exactly like the deployed bundle.

## Fail-closed startup

Startup is aborted, never silently downgraded, when:

- the requested profile is not `cloud` + `production` (use `pnpm dev` /
  `pnpm dev:cloud` for development lifecycles);
- an edge is not a domain-only HTTPS origin, or is not in the declared allow-list;
- `<edge>/healthz` does not answer (`--allow-unreachable` skips only this check).

## Stop and verification

- `pnpm stop` reclaims only the processes and ports this repository's development
  session registered; it never touches deployed services.
- `node --test tests/contract/online-api-dev.contract.test.mjs` verifies the edge
  allow-list, parameter parsing, renderer environment, and the shared fan-out table.
- `pnpm check:pnpm-script-standard`, `pnpm check:browser-build-scripts`, and
  `pnpm topology:validate` verify the command and topology contracts.
