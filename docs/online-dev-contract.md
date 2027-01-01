# Online Dev Contract

`pnpm prod` runs a local client of `sdkwork-agents` against an already deployed
environment. The normative authority is
[`APP_ONLINE_DEV_SPEC.md`](../../sdkwork-specs/APP_ONLINE_DEV_SPEC.md); the browser
face is [`PNPM_SCRIPT_SPEC.md` §3.1](../../sdkwork-specs/PNPM_SCRIPT_SPEC.md).
The machine contract is [topology.spec.json](../specs/topology.spec.json); the
edge carriers are in
[etc/topology/overrides/cloud.production.env](../etc/topology/overrides/cloud.production.env).

## Entry

`prod` is pinned to deployment profile `cloud` and environment `production`. It
starts only client-side tooling: no local API gateway, worker, database,
migration, seed, build, package, or deployment process runs.

```bash
pnpm prod                                   # PC renderer
pnpm prod -- --architecture h5              # H5 renderer
pnpm prod -- --architecture pc,h5           # PC and H5 in one session
pnpm prod -- --architecture browser         # both browser renderers
pnpm prod -- --architecture mini-program    # generated runtime env + devtools
pnpm prod -- --architecture flutter --device windows
pnpm prod -- --architecture all             # every automated surface
pnpm prod -- --architecture all --dry-run   # plan only
pnpm prod -- --api-origin https://api.birdcoder.com
pnpm prod -- --browser-api-origin https://api.birdcoder.com
pnpm prod -- --same-origin-fanout           # explicit fallback when the edge cannot allow the origin
pnpm stop
```

`all` selects every surface that has an automated local runner. `harmony` is a
manual target: it must be requested explicitly and fails closed with DevEco
guidance instead of pretending to start.

`--architecture` also accepts a comma-separated list (`pc,h5`) and the
`browser` alias (PC + H5). On Windows `pnpm stop` reclaims the session with a
forced process-tree termination, so the `prod` command itself may report exit
code 1 after a successful stop; the ports are released and the session record
is removed.

## Edge

| Key | Meaning |
| --- | --- |
| `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET` | primary online edge (`https://api.birdcoder.com`) |
| `SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS` | allow-list `--api-origin` / `--browser-api-origin` may confirm |
| `SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT` | PC renderer port (`5324`) |
| `SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT` | H5 renderer port (`5325`) |

Values are domain-only HTTPS origins. The profile is the only edge authority:
`--api-origin` can confirm a declared edge and can never repoint it. One session
selects one edge for every surface. Startup fails closed when the edge
`/healthz` is unreachable, unless `--allow-unreachable` is passed explicitly.

Renderer ports resolve in this order: `--port` (single surface only) →
process environment (`SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT` /
`SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT`) → the `cloud.production` profile →
the registry default. The process override exists so a renderer can be moved
onto an origin the deployed edge already allows without editing the profile.

## Runtime targets

| Target | Local runner | How the edge reaches the client |
| --- | --- | --- |
| `pc`, `h5` | Vite dev server | cloud style by default: the client SDK base URLs are `<edge>/app/v3/api` (and the edge for appbase/open bases), exactly like the deployed cloud client. The browser document is served locally on the renderer origin, which the deployed edge must allow in its local debug CORS allow-list. `--same-origin-fanout` is the explicit fallback that keeps the renderer origin as the base and proxies `/app/v3/api`, `/backend/v3/api`, `/agent/v3/api`, `/gateway/v3/api`, `/healthz`, `/livez`, `/readyz` server-side. |
| `mini-program` | generated runtime env + WeChat devtools | `build-runtime.mjs --api-origin <edge>` pins `<edge>/app/v3/api` in the generated runtime env and records the edge in `build-manifest.json`; committed profile files are never edited |
| `flutter` | `flutter run -d <device>` | compile-time defines: `--dart-define-from-file=env/sdkwork.cloud.production.json` (carries `SDKWORK_ACCESS_TOKEN`) plus `--dart-define=SDKWORK_AGENTS_APP_API_BASE_URL=<edge>/app/v3/api`, `SDKWORK_ENVIRONMENT=production`, `SDKWORK_DEPLOYMENT_PROFILE=cloud`, `SDKWORK_PROFILE_ID=cloud.production`; the per-command defines override only the profile's URL/lifecycle keys |
| `harmony` | DevEco Studio (manual) | select the `cloud.production` runtime profile in the IDE; the launcher refuses to start it automatically |

The WeChat devtools setting "skip legal domain verification" is a workstation
setting, not part of this contract; a production preview still needs the domain
whitelisted.

## Credentials and safety

Every surface initializes the selected profile's committed **public application
access token** (`SDKWORK_ACCESS_TOKEN`, `token_class:application`). It is SaaS
isolation material, not a session credential, and the first credential-entry
request fails before dispatch (`access-token-only request requires Access-Token
before request dispatch`) when it is absent
(`APP_ACCESS_TOKEN_SPEC.md`, `IAM_CREDENTIAL_ENTRY_SPEC.md` §4/§5.3).

| Surface | How the public token reaches the client |
| --- | --- |
| `pc`, `h5` | `createSdkworkPublicApplicationAccessTokenVitePlugin` serves and builds the selected `.env.<profile-id>` token as a same-origin bootstrap asset; the development-only user-private handoff stays separate |
| `mini-program` | `build-runtime.mjs` projects the profile into `src/runtime/runtime-env.js`, and `src/app.js` passes its `SDKWORK_ACCESS_TOKEN` to the SDK bootstrap when no session token exists |
| `flutter` | `--dart-define-from-file=env/sdkwork.cloud.production.json` supplies `SDKWORK_ACCESS_TOKEN`; the per-command `--dart-define` values override the URL and lifecycle keys |
| `harmony` | selecting the `cloud.production` profile in DevEco Studio carries the same token from `config/app/runtime-env.cloud.production.json` |

The value is the committed profile token materialized by
`pnpm workflow:materialize-client-env` with the installation's
`SDKWORK_DEPLOY_APPLICATION_ID`. No fixture, generated development bootstrap,
private operator credential, or session token is embedded.

### Registration and anchor

The application is registered by the embedded IAM bootstrap at gateway boot:
`ensure_tenant_application_from_app_root` reads
[`agent.app.config.json`](../agent.app.config.json) and ensures the tenant
application, the IAM installation, and the lifecycle environment row before the
router accepts traffic (`IAM_APPLICATION_BOOTSTRAP_SPEC.md` §5.1). The
installation's deploy-application anchor is the `app_id`/`aud` of every public
application token.

The deployed gateway also has to admit that anchor: its
`GATEWAY_IAM_ALLOWED_AUDIENCES` must list it (a token naming an unlisted
application is refused with `40103 IAM credential audience is not allowed for
this application host`), and the installation must be `enabled` with an
`active` `iam_application_installation_environment` row for every lifecycle a
token claims.

That anchor is recorded as `SDKWORK_DEPLOY_APPLICATION_ID` in
[`etc/topology/base.env`](../etc/topology/base.env) and is therefore part of
every resolved profile layer. Materializing the client matrix with it rewrites
PC/H5 `.env.<profile-id>`, the mini program
`config/mini-program/runtime-env.<profile-id>.json`, the Flutter
`env/sdkwork.<profile-id>.json`, and the Harmony profile with a token that names
the registered deployment instead of the `__SDKWORK_DEPLOY_APPLICATION_ID__`
placeholder:

```bash
SDKWORK_DEPLOY_APPLICATION_ID=390154392411574272 pnpm workflow:materialize-client-env
SDKWORK_DEPLOY_APPLICATION_ID=390154392411574272 \
  node ../sdkwork-specs/tools/check-app-access-token-env.mjs --root .
SDKWORK_DEPLOY_APPLICATION_ID=390154392411574272 \
  node ../sdkwork-specs/tools/check-release-access-token-env.mjs --root .
```

The development bootstrap credential in
`~/.sdkwork/agents/credentials/standalone.development.json` is a short-lived
loopback fixture and is not the committed public token. When it expires, renew it
through the canonical provider instead of editing the file:

```bash
node ../sdkwork-iam/scripts/dev/ensure-repo-bootstrap-access-token.mjs \
  --repo-root . --environment development --refresh
```

- The client logs in interactively against the online IAM, exactly like the
  deployed client; after login the session tokens replace the public token in
  the TokenManager.
- The session never registers applications, provisions credentials, seeds data,
  or widens a deployed CORS allow-list.
- Browser cloud-style access is cross-origin by design: the deployed edge must
  allow `http://127.0.0.1:5324` / `http://127.0.0.1:5325` (and the `localhost`
  forms) in `GATEWAY_CORS_LOCAL_DEBUG_ORIGINS` or the admin-managed CORS
  policy. Without that allowance every preflight fails; the launcher reports
  the renderer origins it needs instead of silently switching transports.
- `prod` is not release, deploy, or packaging evidence.
- `pnpm stop` reclaims only the session this repository registered.

## OEM-selected PC/H5 mode

The catalog and domain-named surface configs are owned by the OEM standard.
Online dev selects an OEM only through `--oem-domain <domain>` or
`SDKWORK_OEM_DOMAIN`; the catalog default and a binding key never select it.

```bash
pnpm prod -- --oem-domain birdcoder.com
pnpm prod -- --oem-domain birdcoder.com --dry-run
SDKWORK_OEM_DOMAIN=birdcoder.com pnpm prod
```

This mode starts the verified PC and H5 renderers together against the selected
binding's `environments.production.apiBaseUrl` (for `birdcoder.com`,
`https://api.birdcoder.com`). Before either renderer starts, the launcher
verifies the domain-named `cloud.production` surface files, their binding and
manifest, and each surface's public application access token claims. PC and H5
receive their own surface overlays and tokens; one surface's token is never
reused for the other. Files under `etc/oem/` and the committed default-brand
carriers are read only by this development command.

OEM mode does not rewrite carriers. A missing or stale context fails closed and
reports the explicit
`node ../sdkwork-specs/tools/oem-build-context.mjs --root . --oem-domain <domain>`
materialization step. It cannot be combined with `--architecture`, `--port`,
`--device`, `--api-origin`, `--browser-api-origin`, or
`--same-origin-fanout`; those flags belong to the profile-driven plan. The OEM
dry-run prints the binding key/domain, edge, and both verified surface-config
paths without starting a process or making a network request. A real session
still checks `/healthz`, records both renderer pids in the shared session file,
and never widens the deployed CORS policy.

## Verification

```bash
node ../sdkwork-specs/tools/check-online-dev-standard.mjs --root .
node --test tests/online-dev.contract.test.mjs
pnpm prod -- --architecture all --dry-run
pnpm prod -- --architecture mini-program --dry-run
pnpm prod -- --architecture flutter --dry-run
pnpm prod -- --oem-domain birdcoder.com --dry-run
```
