#!/usr/bin/env node
/**
 * Online API development surface: `pnpm prod`.
 *
 * `PNPM_SCRIPT_SPEC.md` §3.1 makes `prod` the single governed development entry
 * point for an already deployed lifecycle environment. It starts only the
 * developer-facing browser renderer and reaches the deployed API edge through the
 * dev server's server-side fan-out, so the browser document stays same-origin `/`
 * and no deployed CORS allow-list has to be widened for a developer workstation.
 *
 * The edge is not a second authority: the selected origin must be one the
 * `cloud.production` topology profile declares. `--api-origin` and
 * `--browser-api-origin` therefore only *confirm* a declared edge; an undeclared
 * origin fails closed instead of silently repointing the debug surface.
 *
 * Usage (from the repository root):
 *
 *   pnpm prod                                        # PC renderer, default edge
 *   pnpm prod -- --architecture h5                   # H5 renderer
 *   pnpm prod -- --architecture all                  # both renderers
 *   pnpm prod -- --api-origin https://api.birdcoder.com
 *   pnpm prod -- --browser-api-origin https://api.birdcoder.com
 *   pnpm prod -- --port 5324
 *   pnpm prod -- --dry-run                           # print the resolved plan
 *
 * `--api-origin` selects one of the declared fan-out edges. The default is the
 * first declared edge, which is the online `api.birdcoder.com` gateway.
 *
 * `--browser-api-origin` switches to the explicit cross-origin exception of
 * §3.1: the renderer calls the edge directly instead of through the dev server.
 * The deployed gateway must then allow the local renderer origin in its CORS
 * allow-list, otherwise every API call fails preflight; the runner warns instead
 * of pretending the mode is equivalent.
 */

import { spawn, spawnSync } from 'node:child_process';
import { createRequire } from 'node:module';
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { parseArgs } from 'node:util';
import { fileURLToPath } from 'node:url';

import {
  canonicalRepositoryRoot,
  createTopologyRuntime,
  loadEnvFile,
  loadTopologySpec,
  removeRuntimeStateFile,
  resolveRepositoryRuntimeStateDirectory,
  writePrivateJsonAtomically,
} from '@sdkwork/app-topology';
import {
  assertApplicationAccessToken,
  isApplicationAccessTokenPendingAppId,
} from '../../sdkwork-specs/tools/app-access-token.mjs';
import { resolveSelectedOem } from '../../sdkwork-specs/tools/oem-binding.mjs';
import { assertOemSurfaceConfigFile } from '../../sdkwork-specs/tools/oem-surface-config.mjs';
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ONLINE_PROFILE_ID = 'cloud.production';
const ONLINE_DEPLOYMENT_PROFILE = 'cloud';
const ONLINE_ENVIRONMENT = 'production';
const EDGE_ORIGIN_ENV = 'SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET';
const EDGE_ORIGIN_LIST_ENV = 'SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS';
const SESSION_HEARTBEAT_MS = 2000;
const EDGE_ORIGIN_PATTERN = /^https:\/\/[a-z0-9-]+(?:\.[a-z0-9-]+)+\/?$/u;
const LOOPBACK_HOSTNAMES = new Set(['localhost', '127.0.0.1', '0.0.0.0', '[::1]', '::1']);

/**
 * Runtime surfaces `--architecture` can select.
 *
 * `kind` decides how the selected online edge reaches the client
 * (`APP_ONLINE_DEV_SPEC.md` §4):
 *
 * - `vite`: browser renderer; the dev server fans the API prefixes out to the
 *   edge server-side and the browser document stays same-origin.
 * - `mini-program`: the generated runtime env pins the edge and the platform
 *   devtools own the preview.
 * - `flutter`: `flutter run` receives the edge as compile-time defines.
 * - `manual`: the runtime target has no automatable local runner here; the
 *   surface only plans and fails closed with platform guidance.
 */
export const ONLINE_DEVELOPMENT_SURFACES = Object.freeze({
  pc: Object.freeze({
    id: 'pc',
    label: 'PC',
    kind: 'vite',
    appRoot: 'apps/sdkwork-agents-pc',
    portEnv: 'SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT',
    defaultPort: 5324,
    envPrefix: 'VITE_SDKWORK_AGENTS_PC',
  }),
  h5: Object.freeze({
    id: 'h5',
    label: 'H5',
    kind: 'vite',
    appRoot: 'apps/sdkwork-agents-h5',
    portEnv: 'SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT',
    defaultPort: 5325,
    envPrefix: 'VITE_SDKWORK_AGENTS_H5',
  }),
  'mini-program': Object.freeze({
    id: 'mini-program',
    label: 'Mini program',
    kind: 'mini-program',
    appRoot: 'apps/sdkwork-agents-mini-program',
    runtimeEnvProfile: 'cloud.production',
  }),
  flutter: Object.freeze({
    id: 'flutter',
    label: 'Flutter',
    kind: 'flutter',
    appRoot: 'apps/sdkwork-agents-flutter-mobile',
  }),
  harmony: Object.freeze({
    id: 'harmony',
    label: 'HarmonyOS',
    kind: 'manual',
    appRoot: 'apps/sdkwork-agents-harmony-mobile',
    guidance:
      'Run the cloud.production runtime profile in DevEco Studio and point the SDK base URL at the '
      + 'selected online edge; this repository has no automatable DevEco runner.',
  }),
});

function fail(message) {
  throw new Error(message);
}

function readSurfacePorts(profileEnv, overrides = {}) {
  const ports = {};
  for (const surface of Object.values(ONLINE_DEVELOPMENT_SURFACES)) {
    if (surface.kind !== 'vite') {
      continue;
    }
    // CLI `--port` wins, then a per-surface process override (useful when the
    // deployed edge only allows a specific local origin), then the profile, then
    // the registry default.
    const raw = overrides[surface.id]
      ?? process.env[surface.portEnv]
      ?? profileEnv[surface.portEnv]
      ?? surface.defaultPort;
    const port = Number(raw);
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      throw new Error(`${surface.portEnv} must be an integer TCP port between 1 and 65535, got ${raw}.`);
    }
    ports[surface.id] = port;
  }
  return ports;
}

function resolveViteBin(appRelativeRoot) {
  const appRoot = path.resolve(REPO_ROOT, appRelativeRoot);
  const directCandidates = [
    path.join(appRoot, 'node_modules', 'vite', 'bin', 'vite.js'),
    path.join(REPO_ROOT, 'node_modules', 'vite', 'bin', 'vite.js'),
  ];
  const direct = directCandidates.find((candidate) => fs.existsSync(candidate));
  if (direct) return direct;
  try {
    const resolver = createRequire(path.join(appRoot, 'package.json'));
    let cursor = path.dirname(resolver.resolve('vite'));
    while (cursor !== path.dirname(cursor)) {
      const manifest = path.join(cursor, 'package.json');
      if (fs.existsSync(manifest)) {
        try {
          if (JSON.parse(fs.readFileSync(manifest, 'utf8')).name === 'vite') {
            const bin = path.join(cursor, 'bin', 'vite.js');
            if (fs.existsSync(bin)) return bin;
          }
        } catch {
          // Keep walking to the package root.
        }
      }
      cursor = path.dirname(cursor);
    }
  } catch {
    // Report the installation hint from the caller.
  }
  return '';
}

/**
 * Normalize one declared edge origin.
 *
 * A fan-out target is a deployed domain: credentials, ports, paths, loopback and
 * raw IP literals are all workstation leakage into a deployable profile value.
 *
 * @param {string} value candidate origin.
 * @param {string} [label] value name used in the error message.
 * @returns {string} normalized origin.
 */
export function normalizeOnlineEdgeOrigin(value, label = EDGE_ORIGIN_ENV) {
  const raw = String(value ?? '').trim();
  if (!raw) {
    throw new Error(`${label} must declare a deployed HTTPS edge origin.`);
  }
  if (!EDGE_ORIGIN_PATTERN.test(raw)) {
    throw new Error(`${label} must be a domain-only HTTPS origin such as https://api.birdcoder.com, got ${raw}.`);
  }
  let parsed;
  try {
    parsed = new URL(raw);
  } catch {
    throw new Error(`${label} is not an absolute URL: ${raw}.`);
  }
  if (parsed.protocol !== 'https:') {
    throw new Error(`${label} must use HTTPS: ${raw}.`);
  }
  if (LOOPBACK_HOSTNAMES.has(parsed.hostname.toLowerCase())) {
    throw new Error(`${label} must name a deployed edge, not loopback: ${raw}.`);
  }
  if (parsed.port !== '' || parsed.username !== '' || parsed.password !== '') {
    throw new Error(`${label} must not carry a port or credentials: ${raw}.`);
  }
  if (parsed.pathname !== '/' || parsed.search !== '' || parsed.hash !== '') {
    throw new Error(`${label} must be an origin without path, query, or fragment: ${raw}.`);
  }
  return parsed.origin;
}

/**
 * Read the edge origins a topology profile declares for the online dev surface.
 *
 * @param {Record<string, string>} profileEnv resolved topology profile values.
 * @returns {{ defaultOrigin: string, allowed: string[] }} declared edges, primary first.
 */
export function resolveDeclaredDevEdges(profileEnv = {}) {
  const allowed = [];
  const register = (value, label) => {
    const origin = normalizeOnlineEdgeOrigin(value, label);
    if (!allowed.includes(origin)) {
      allowed.push(origin);
    }
  };
  const primary = String(profileEnv[EDGE_ORIGIN_ENV] ?? '').trim();
  if (!primary) {
    throw new Error(
      `${ONLINE_PROFILE_ID} must declare ${EDGE_ORIGIN_ENV} so the prod dev surface has one declared fan-out edge.`,
    );
  }
  register(primary, EDGE_ORIGIN_ENV);
  for (const entry of String(profileEnv[EDGE_ORIGIN_LIST_ENV] ?? '').split(',')) {
    if (entry.trim()) {
      register(entry, EDGE_ORIGIN_LIST_ENV);
    }
  }
  return { defaultOrigin: allowed[0], allowed };
}

/**
 * Resolve the requested edge against the declared set.
 *
 * @param {{ requested?: string, declared: { defaultOrigin: string, allowed: string[] }, flag?: string }} options
 * @returns {string} selected origin.
 */
export function selectDeclaredDevEdge({ requested, declared, flag = '--api-origin' }) {
  const candidate = String(requested ?? '').trim();
  if (!candidate) {
    return declared.defaultOrigin;
  }
  const origin = normalizeOnlineEdgeOrigin(candidate, flag);
  if (!declared.allowed.includes(origin)) {
    throw new Error(
      `${flag} ${origin} is not declared by ${ONLINE_PROFILE_ID}; `
      + `the online dev surface never repoints the topology profile (declared: ${declared.allowed.join(', ')}).`,
    );
  }
  return origin;
}

/**
 * Resolve which browser surfaces `--architecture` selects.
 *
 * @param {string | undefined} value architecture token.
 * @returns {ReadonlyArray<{ id: string, label: string, appRoot: string, portEnv: string, defaultPort: number, envPrefix: string }>} surfaces.
 */
export function resolveSelectedSurfaces(value) {
  const surfaces = Object.values(ONLINE_DEVELOPMENT_SURFACES);
  const tokens = String(value ?? 'pc')
    .split(',')
    .map((token) => token.trim().toLowerCase())
    .filter((token) => token.length > 0);
  if (tokens.length === 0) {
    tokens.push('pc');
  }
  const selected = [];
  const add = (surface) => {
    if (!selected.some((entry) => entry.id === surface.id)) {
      selected.push(surface);
    }
  };
  for (const token of tokens) {
    if (token === 'all') {
      // `all` selects every surface with an automated local runner. A `manual`
      // surface (an IDE-owned runtime target) must be requested explicitly so
      // its platform guidance is never skipped by a bulk selection.
      for (const surface of surfaces.filter((entry) => entry.kind !== 'manual')) {
        add(surface);
      }
      continue;
    }
    if (token === 'browser') {
      for (const surface of surfaces.filter((entry) => entry.kind === 'vite')) {
        add(surface);
      }
      continue;
    }
    const surface = ONLINE_DEVELOPMENT_SURFACES[token];
    if (!surface) {
      throw new Error(
        `--architecture must be one of ${surfaces.map((entry) => entry.id).join(', ')}, `
        + `browser, all, or a comma-separated list of those, got ${value}.`,
      );
    }
    add(surface);
  }
  if (selected.length === 0) {
    throw new Error('--architecture did not select a surface.');
  }
  return selected;
}

/**
 * Compose the renderer document base.
 *
 * Same-origin fan-out keeps the renderer on its own dev-server origin; the
 * cross-origin exception points the renderer at the edge itself.
 *
 * @param {{ crossOrigin: string, rendererOrigin: string }} options
 * @returns {string} renderer base URL.
 */
export function resolveRendererBaseUrl({ crossOrigin, rendererOrigin }) {
  return crossOrigin ? crossOrigin : rendererOrigin;
}

/**
 * Build the environment a Vite renderer needs for the online API surface.
 *
 * The keys mirror the committed `.env.cloud.production` carriers so a prod
 * session resolves the same lifecycle identity as the deployed bundle, while the
 * base URLs stay on the local renderer origin for the fan-out mode.
 *
 * The renderer initializes the selected profile's committed public application
 * access token from its `.env.<profile-id>` file through the IAM Vite plugin, as
 * the deployed bundle does (`IAM_CREDENTIAL_ENTRY_SPEC.md` §4). That token is
 * SaaS isolation material, never a session or private operator credential, so
 * credential entry can dispatch before the operator signs in interactively.
 *
 * @param {{ surface: object, baseUrl: string, edgeOrigin: string,
 *   deploymentProfile: string, environment: string, profileId: string }} options
 * @returns {Record<string, string>} renderer environment.
 */
export function createOnlineRendererEnv({
  surface,
  baseUrl,
  edgeOrigin,
  deploymentProfile = ONLINE_DEPLOYMENT_PROFILE,
  environment = ONLINE_ENVIRONMENT,
  profileId = ONLINE_PROFILE_ID,
}) {
  const normalizedBase = String(baseUrl).replace(/\/+$/u, '');
  const appApiBaseUrl = `${normalizedBase}/app/v3/api`;
  const backendApiBaseUrl = `${normalizedBase}/backend/v3/api`;
  const common = {
    SDKWORK_DEPLOYMENT_PROFILE: deploymentProfile,
    SDKWORK_ENVIRONMENT: environment,
    SDKWORK_AGENTS_DEPLOYMENT_PROFILE: deploymentProfile,
    SDKWORK_AGENTS_ENVIRONMENT: environment,
    SDKWORK_AGENTS_PROFILE_ID: profileId,
    SDKWORK_AGENTS_RUNTIME_TARGET: 'browser',
    SDKWORK_DEV_API_PROXY_TARGET: edgeOrigin,
    VITE_SDKWORK_DEPLOYMENT_PROFILE: deploymentProfile,
    VITE_SDKWORK_ENVIRONMENT: environment,
    VITE_SDKWORK_PROFILE_ID: profileId,
    VITE_SDKWORK_RUNTIME_TARGET: 'browser',
    VITE_SDKWORK_AGENTS_PLATFORM_API_GATEWAY_HTTP_URL: normalizedBase,
    [`${surface.envPrefix}_DEPLOYMENT_PROFILE`]: deploymentProfile,
    [`${surface.envPrefix}_ENVIRONMENT`]: environment,
    [`${surface.envPrefix}_PROFILE_ID`]: profileId,
    [`${surface.envPrefix}_RUNTIME_TARGET`]: 'browser',
    [`${surface.envPrefix}_APPLICATION_PUBLIC_HTTP_URL`]: normalizedBase,
    [`${surface.envPrefix}_APP_API_BASE_URL`]: appApiBaseUrl,
    [`${surface.envPrefix}_APPBASE_APP_API_BASE_URL`]: normalizedBase,
  };
  if (surface.id === 'h5') {
    return {
      ...common,
      [`${surface.envPrefix}_BACKEND_API_BASE_URL`]: backendApiBaseUrl,
      [`${surface.envPrefix}_APPBASE_LOGIN_URL`]: normalizedBase,
    };
  }
  return {
    ...common,
    [`${surface.envPrefix}_DRIVE_APP_API_BASE_URL`]: appApiBaseUrl,
    [`${surface.envPrefix}_COMMUNITY_APP_API_BASE_URL`]: appApiBaseUrl,
    [`${surface.envPrefix}_COMMUNITY_OPEN_API_BASE_URL`]: normalizedBase,
    [`${surface.envPrefix}_GENERATIONS_APP_API_BASE_URL`]: appApiBaseUrl,
    [`${surface.envPrefix}_SKILLS_APP_API_BASE_URL`]: appApiBaseUrl,
    [`${surface.envPrefix}_FEEDS_OPEN_API_BASE_URL`]: normalizedBase,
  };
}

/**
 * Build the mini program runtime env for the selected edge.
 *
 * The mini program has no dev server: its runtime env module is generated from
 * the committed `cloud.production` profile and shipped with the bundle. The
 * generator accepts `--api-origin` so this session pins the single selected
 * edge in the generated output without editing a committed profile file
 * (`APP_ONLINE_DEV_SPEC.md` §4).
 *
 * @param {{ edgeOrigin: string }} options
 * @returns {string[]} arguments for `apps/sdkwork-agents-mini-program/scripts/build-runtime.mjs`.
 */
export function createMiniProgramBuildArgs({ edgeOrigin }) {
  return [
    'scripts/build-runtime.mjs',
    '--deployment-profile', ONLINE_DEPLOYMENT_PROFILE,
    '--environment', ONLINE_ENVIRONMENT,
    '--api-origin', edgeOrigin,
  ];
}

/**
 * Build the `flutter run` invocation for the selected edge.
 *
 * The Flutter root reads its base URL from `String.fromEnvironment`, so the
 * edge is injected as compile-time defines on the command line and never in a
 * source file.
 *
 * The selected committed profile file is passed with
 * `--dart-define-from-file` so the build also initializes that profile's public
 * application access token (`SDKWORK_ACCESS_TOKEN`) instead of requiring a
 * hand-written `--dart-define` (`IAM_CREDENTIAL_ENTRY_SPEC.md` section 5.3).
 * Individual `--dart-define` values below override the file's URL keys with the
 * edge this session selected; the token itself comes from the profile file.
 *
 * @param {{ edgeOrigin: string, device: string }} options
 * @returns {string[]} `flutter run` arguments.
 */
export function createFlutterRunArgs({ edgeOrigin, device }) {
  const resolvedDevice = String(device ?? '').trim();
  return [
    'run',
    '-d', resolvedDevice || '<device>',
    `--dart-define-from-file=${resolveFlutterProfileFile()}`,
    `--dart-define=SDKWORK_AGENTS_APP_API_BASE_URL=${edgeOrigin}/app/v3/api`,
    `--dart-define=SDKWORK_ENVIRONMENT=${ONLINE_ENVIRONMENT}`,
    `--dart-define=SDKWORK_DEPLOYMENT_PROFILE=${ONLINE_DEPLOYMENT_PROFILE}`,
    `--dart-define=SDKWORK_PROFILE_ID=${ONLINE_PROFILE_ID}`,
  ];
}

/**
 * The committed Flutter dart-define profile selected by the online dev surface.
 *
 * It is repository-relative here and app-relative in the `flutter run`
 * invocation, because the runner spawns Flutter with the app root as cwd.
 *
 * @returns {string} profile path relative to the Flutter app root.
 */
export function resolveFlutterProfileFile() {
  return `env/sdkwork.${ONLINE_PROFILE_ID}.json`;
}

/** Fail closed when a Flutter surface is launched without a target device. */
export function assertFlutterDevice(device) {
  if (String(device ?? '').trim()) {
    return;
  }
  throw new Error(
    'Flutter online dev needs a device: pass --device <id> or set '
    + 'SDKWORK_AGENTS_FLUTTER_DEVICE (for example `windows`, `chrome`, or a device id from `flutter devices`).',
  );
}

/**
 * Resolve the complete online dev plan for the selected surfaces.
 *
 * Exported so the contract test can pin the per-runtime edge injection without
 * starting any tool.
 *
 * @param {{ surfaces: ReadonlyArray<object>, ports: Record<string, number>,
 *   edgeOrigin: string, browserApiOrigin?: string, sameOriginFanout?: boolean,
 *   device?: string }} options
 * @returns {ReadonlyArray<object>} one plan entry per surface.
 */
export function buildOnlineDevPlan({
  surfaces,
  ports,
  edgeOrigin,
  browserApiOrigin = '',
  sameOriginFanout = false,
  device = '',
}) {
  return surfaces.map((surface) => {
    if (surface.kind === 'vite') {
      const rendererOrigin = `http://127.0.0.1:${ports[surface.id]}`;
      // Cloud-style is the default: the browser uses the deployed edge as its
      // API base exactly like the deployed client does. `--same-origin-fanout`
      // keeps the renderer origin as the base and reaches the edge through the
      // dev server when the deployed edge cannot allow the local origin.
      const cloudBaseUrl = browserApiOrigin || edgeOrigin;
      const baseUrl = sameOriginFanout
        ? resolveRendererBaseUrl({ crossOrigin: '', rendererOrigin })
        : cloudBaseUrl;
      const env = createOnlineRendererEnv({ surface, baseUrl, edgeOrigin });
      const viteBin = resolveViteBin(surface.appRoot);
      return {
        surface,
        kind: surface.kind,
        appRoot: surface.appRoot,
        port: ports[surface.id],
        rendererOrigin,
        baseUrl,
        mode: sameOriginFanout ? 'same-origin-dev-server-fan-out' : 'cloud-edge-base',
        env,
        envKeys: Object.keys(env).sort(),
        runner: viteBin ? {
          command: process.execPath,
          args: [
            viteBin,
            '--host', '127.0.0.1',
            '--port', String(ports[surface.id]),
            '--strictPort',
            '--mode', ONLINE_PROFILE_ID,
          ],
        } : {
          command: 'pnpm',
          args: [
            'exec', 'vite',
            '--host', '127.0.0.1',
            '--port', String(ports[surface.id]),
            '--strictPort',
            '--mode', ONLINE_PROFILE_ID,
          ],
        },
      };
    }
    if (surface.kind === 'mini-program') {
      return {
        surface,
        kind: surface.kind,
        appRoot: surface.appRoot,
        env: {},
        envKeys: [],
        runner: {
          command: process.execPath,
          args: createMiniProgramBuildArgs({ edgeOrigin }),
        },
        instructions: `Open ${surface.appRoot} in the WeChat devtools and enable "skip legal domain verification" for local debugging.`,
      };
    }
    if (surface.kind === 'flutter') {
      return {
        surface,
        kind: surface.kind,
        appRoot: surface.appRoot,
        env: {},
        envKeys: [
          `dart-define-from-file:${resolveFlutterProfileFile()}`,
          'dart-define:SDKWORK_AGENTS_APP_API_BASE_URL',
        ],
        runner: {
          command: 'flutter',
          args: createFlutterRunArgs({ edgeOrigin, device }),
        },
      };
    }
    return {
      surface,
      kind: surface.kind,
      appRoot: surface.appRoot,
      env: {},
      envKeys: [],
      runner: null,
      guidance: surface.guidance,
    };
  });
}

function parseCli(argv) {
  // `pnpm prod -- --architecture h5` forwards the separator itself because the
  // script is a direct `node` invocation, not a `pnpm run` delegation.
  const args = argv.filter((token) => token !== '--');
  const { values } = parseArgs({
    args,
    options: {
      architecture: { type: 'string' },
      'client-architecture': { type: 'string' },
      'oem-domain': { type: 'string' },
      'api-origin': { type: 'string' },
      'browser-api-origin': { type: 'string' },
      'same-origin-fanout': { type: 'boolean', default: false },
      port: { type: 'string' },
      device: { type: 'string' },
      'deployment-profile': { type: 'string', default: ONLINE_DEPLOYMENT_PROFILE },
      environment: { type: 'string', default: ONLINE_ENVIRONMENT },
      'dry-run': { type: 'boolean', default: false },
      'allow-unreachable': { type: 'boolean', default: false },
      help: { type: 'boolean', short: 'h', default: false },
    },
    strict: true,
  });
  if (values.help) {
    return { help: true };
  }
  if (values['deployment-profile'] !== ONLINE_DEPLOYMENT_PROFILE) {
    throw new Error(
      `prod is pinned to deployment profile ${ONLINE_DEPLOYMENT_PROFILE}; use pnpm dev or pnpm dev:cloud for standalone/cloud development.`,
    );
  }
  if (values.environment !== ONLINE_ENVIRONMENT) {
    throw new Error(
      `prod is pinned to environment ${ONLINE_ENVIRONMENT}; use pnpm dev or pnpm dev:cloud for development lifecycles.`,
    );
  }
  const architecture = values.architecture ?? values['client-architecture'];
  const port = values.port === undefined ? undefined : String(values.port);
  return {
    architecture,
    'oem-domain': values['oem-domain'],
    'api-origin': values['api-origin'],
    'browser-api-origin': values['browser-api-origin'],
    'same-origin-fanout': values['same-origin-fanout'],
    port,
    device: values.device,
    'dry-run': values['dry-run'],
    'allow-unreachable': values['allow-unreachable'],
  };
}

function sessionFilePath() {
  return path.join(
    resolveRepositoryRuntimeStateDirectory({ repoRoot: REPO_ROOT, owner: 'sdkwork-app' }),
    'development-session.json',
  );
}

function writeSession(session) {
  writePrivateJsonAtomically(sessionFilePath(), {
    ...session,
    schemaVersion: 1,
    repoRoot: canonicalRepositoryRoot(REPO_ROOT),
    supervisorPid: process.pid,
    heartbeatAt: new Date().toISOString(),
  });
}

function clearSession() {
  removeRuntimeStateFile(sessionFilePath());
}

function pnpmInvocation(args) {
  const execPath = process.env.npm_execpath;
  if (execPath && fs.existsSync(execPath)) {
    if (/\.(?:cjs|mjs|js)$/u.test(execPath)) {
      return { command: process.execPath, args: [execPath, ...args], shell: false };
    }
    // pnpm 12 may be installed as a native standalone executable instead of a
    // JS entrypoint. Spawn it directly; Windows cmd shims are unnecessary and
    // are not always resolvable from pnpm lifecycle child environments.
    return { command: execPath, args, shell: false };
  }
  const pnpm = process.platform === 'win32' ? 'pnpm.cmd' : 'pnpm';
  return { command: pnpm, args, shell: process.platform === 'win32' };
}

/** True when `command` runs; used to fail closed on a missing local toolchain. */
function commandExists(command) {
  const result = spawnSync(command, ['--version'], {
    shell: process.platform === 'win32',
    stdio: 'ignore',
    windowsHide: true,
    timeout: 30_000,
  });
  return result.status === 0;
}

async function assertEdgeReachable(origin) {
  let response;
  try {
    response = await fetch(`${origin}/healthz`, {
      cache: 'no-store',
      redirect: 'error',
      signal: AbortSignal.timeout(10_000),
    });
  } catch (error) {
    throw new Error(
      `online API edge ${origin} is unreachable (${origin}/healthz): `
      + `${error instanceof Error ? error.message : String(error)}. `
      + 'Start it, or pass --allow-unreachable to boot the renderer anyway.',
    );
  }
  if (!response.ok) {
    throw new Error(`online API edge ${origin}/healthz returned HTTP ${response.status}.`);
  }
}

function waitForExit(child, timeoutMs = 5_000) {
  if (child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, timeoutMs);
    child.once('exit', () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

async function stopChild(child) {
  if (!child || child.exitCode !== null || child.signalCode !== null) {
    return;
  }
  if (process.platform === 'win32') {
    await new Promise((resolve) => {
      const killer = spawn('taskkill.exe', ['/pid', String(child.pid), '/t', '/f'], {
        shell: false,
        stdio: 'ignore',
      });
      killer.once('error', resolve);
      killer.once('exit', resolve);
    });
    await waitForExit(child);
    return;
  }
  child.kill('SIGTERM');
  await waitForExit(child);
}

function printUsage() {
  console.log([
    'Usage: pnpm prod [-- <options>]',
    '',
    'Options:',
    '  --oem-domain <domain>            start verified PC + H5 against that binding edge',
    '                                   (or set SDKWORK_OEM_DOMAIN; cannot combine with generic flags)',
    '  --architecture <id[,id]|all>     surface(s) to start (default: pc); ids: pc, h5, mini-program,',
    '                                   flutter, harmony; `all` selects every automated runner',
    `  --api-origin <https origin>      declared online edge (default: first ${EDGE_ORIGIN_ENV})`,
    '  --browser-api-origin <https origin>',
    '                                   confirm the browser API base (default: the selected edge)',
    '  --same-origin-fanout             fall back to renderer-origin bases with a dev-server proxy',
    '                                   when the deployed edge cannot allow the local origin',
    '  --port <port>                    override the selected renderer port (single surface only)',
    '  --dry-run                        print the resolved plan without starting a server',
    '  --device <id>                    Flutter device id (or set SDKWORK_AGENTS_FLUTTER_DEVICE)',
    '  --allow-unreachable              start the renderer even when /healthz fails',
    '',
    'The command always runs deployment profile cloud and environment production against an',
    'edge the cloud.production topology profile declares. Browser surfaces call the edge as',
    'their API base (cloud style) by default. Stop it with `pnpm stop`.',
  ].join('\n'));
}

function trimmed(value) {
  return String(value ?? '').trim();
}

export function resolveAgentsOemPlan({ oemDomain, profileEnv }) {
  const selectedOem = resolveSelectedOem({ rootDir: REPO_ROOT, domain: oemDomain, env: {} });
  if (!selectedOem) {
    throw new Error(`OEM domain ${oemDomain} does not resolve to a declared binding.`);
  }
  if (selectedOem.binding.release?.enabled === false) {
    throw new Error(`OEM binding ${selectedOem.key} is staged (release.enabled=false).`);
  }
  const domainName = trimmed(selectedOem.binding.brand?.primaryDomain);
  const environmentBinding = selectedOem.binding.environments?.[ONLINE_ENVIRONMENT];
  if (!environmentBinding) {
    throw new Error(`OEM binding ${selectedOem.key} declares no ${ONLINE_ENVIRONMENT} environment.`);
  }
  const edgeOrigin = normalizeOnlineEdgeOrigin(
    environmentBinding.apiBaseUrl,
    `OEM ${selectedOem.key} ${ONLINE_ENVIRONMENT}.apiBaseUrl`,
  );
  const surfaces = ['pc', 'h5'].map((id) => ONLINE_DEVELOPMENT_SURFACES[id]);
  const ports = readSurfacePorts(profileEnv);
  const plan = buildOnlineDevPlan({
    surfaces,
    ports,
    edgeOrigin,
    sameOriginFanout: false,
  });
  const configPaths = {};
  for (const entry of plan) {
    const surfaceId = `sdkwork-agents-${entry.surface.id}`;
    const appId = trimmed(selectedOem.binding.surfaces?.[surfaceId]?.deployApplicationId);
    if (!appId || isApplicationAccessTokenPendingAppId(appId)) {
      throw new Error(`OEM binding ${selectedOem.key} has no provisioned deploy application anchor for ${surfaceId}.`);
    }
    const verified = assertOemSurfaceConfigFile({
      rootDir: REPO_ROOT,
      domain: domainName,
      surfaceId,
      profileId: ONLINE_PROFILE_ID,
      format: 'vite',
    });
    const values = loadEnvFile(verified.filePath);
    const expected = {
      VITE_SDKWORK_OEM: selectedOem.key,
      VITE_SDKWORK_PRIMARY_DOMAIN: domainName,
      VITE_SDKWORK_PROFILE_ID: ONLINE_PROFILE_ID,
      VITE_SDKWORK_DEPLOYMENT_PROFILE: ONLINE_DEPLOYMENT_PROFILE,
      VITE_SDKWORK_ENVIRONMENT: ONLINE_ENVIRONMENT,
      VITE_SDKWORK_AGENTS_PLATFORM_API_GATEWAY_HTTP_URL: edgeOrigin,
    };
    for (const [key, expectedValue] of Object.entries(expected)) {
      if (values[key] !== expectedValue) {
        throw new Error(
          `OEM surface config ${verified.filePath} declares ${key}=${values[key] ?? '<missing>'}, `
          + `expected ${expectedValue}.`,
        );
      }
    }
    const token = trimmed(values.SDKWORK_ACCESS_TOKEN);
    if (!token) {
      throw new Error(`OEM surface config ${verified.filePath} is missing SDKWORK_ACCESS_TOKEN.`);
    }
    const organizationId = trimmed(environmentBinding.organizationId ?? '0') || '0';
    assertApplicationAccessToken(token, {
      appId,
      tenantId: trimmed(environmentBinding.tenantId),
      organizationId,
      environment: ONLINE_ENVIRONMENT,
      deploymentProfile: ONLINE_DEPLOYMENT_PROFILE,
      runtimeTarget: 'browser',
      loginScope: organizationId === '0' ? 'TENANT' : 'ORGANIZATION',
      ownershipScope: trimmed(selectedOem.binding.tokens?.ownershipScope) || 'TENANT',
    });
    entry.env = { ...entry.env, ...values };
    entry.envKeys = Object.keys(entry.env).sort();
    configPaths[entry.surface.id] = verified.filePath;
  }
  return {
    edgeOrigin,
    plan,
    oem: {
      key: selectedOem.key,
      domain: domainName,
      profileId: ONLINE_PROFILE_ID,
      edgeOrigin,
      surfaceConfigs: Object.fromEntries(Object.entries(configPaths).map(([id, file]) => [
        id,
        path.relative(REPO_ROOT, file).replaceAll('\\', '/'),
      ])),
    },
  };
}

async function main(argv) {
  const options = parseCli(argv);
  if (options.help) {
    printUsage();
    return 0;
  }

  const topology = createTopologyRuntime(
    loadTopologySpec(path.join(REPO_ROOT, 'specs/topology.spec.json')),
    REPO_ROOT,
  );
  const profileEnv = topology.loadProfile(ONLINE_PROFILE_ID);
  const oemDomain = trimmed(options['oem-domain'] ?? process.env.SDKWORK_OEM_DOMAIN);
  let edgeOrigin;
  let browserApiOrigin = '';
  let sameOriginFanout = false;
  let plan;
  let oem;
  let device = '';
  if (oemDomain) {
    const incompatible = [
      ['--architecture', options.architecture],
      ['--api-origin', options['api-origin']],
      ['--browser-api-origin', options['browser-api-origin']],
      ['--same-origin-fanout', options['same-origin-fanout'] ? 'set' : undefined],
      ['--port', options.port],
      ['--device', options.device],
    ].filter(([, value]) => value !== undefined && value !== false && value !== '');
    if (incompatible.length > 0) {
      throw new Error(
        'OEM online dev starts the verified PC/H5 pair against the selected binding edge; '
        + `do not combine --oem-domain with ${incompatible.map(([flag]) => flag).join(', ')}.`,
      );
    }
    const resolved = resolveAgentsOemPlan({ oemDomain, profileEnv });
    edgeOrigin = resolved.edgeOrigin;
    plan = resolved.plan;
    oem = resolved.oem;
  } else {
    const declared = resolveDeclaredDevEdges(profileEnv);
    edgeOrigin = selectDeclaredDevEdge({
      requested: options['api-origin'],
      declared,
      flag: '--api-origin',
    });
    browserApiOrigin = options['browser-api-origin']
      ? selectDeclaredDevEdge({
        requested: options['browser-api-origin'],
        declared,
        flag: '--browser-api-origin',
      })
      : '';
    sameOriginFanout = options['same-origin-fanout'] === true
      || process.env.SDKWORK_ONLINE_DEV_SAME_ORIGIN_FANOUT === 'true';
    const surfaces = resolveSelectedSurfaces(options.architecture);
    if (sameOriginFanout && browserApiOrigin) {
      throw new Error(
        '--same-origin-fanout and --browser-api-origin are mutually exclusive: '
        + 'choose the cloud edge base or the dev-server fan-out.',
      );
    }
    if (browserApiOrigin && surfaces.some((surface) => surface.kind !== 'vite')) {
      throw new Error('--browser-api-origin applies to browser (vite) surfaces only.');
    }
    if (options.port !== undefined
      && (surfaces.length !== 1 || surfaces[0].kind !== 'vite')) {
      throw new Error('--port is valid only when a single browser (vite) surface is selected.');
    }
    const ports = readSurfacePorts(profileEnv, options.port === undefined
      ? {}
      : { [surfaces[0].id]: options.port });
    device = options.device ?? process.env.SDKWORK_AGENTS_FLUTTER_DEVICE ?? '';
    plan = buildOnlineDevPlan({
      surfaces,
      ports,
      edgeOrigin,
      browserApiOrigin,
      sameOriginFanout,
      device,
    });
  }

  if (options['dry-run']) {
    console.log(JSON.stringify({
      profileId: ONLINE_PROFILE_ID,
      edgeOrigin,
      ...(oem ? { oem } : {}),
      browserApiOrigin: browserApiOrigin || null,
      mode: sameOriginFanout ? 'same-origin-dev-server-fan-out' : 'cloud-edge-base',
      surfaces: plan.map((entry) => ({
        id: entry.surface.id,
        kind: entry.kind,
        appRoot: entry.appRoot,
        port: entry.port ?? null,
        rendererOrigin: entry.rendererOrigin ?? null,
        baseUrl: entry.baseUrl ?? null,
        runner: entry.runner
          ? { command: entry.runner.command, args: entry.runner.args }
          : null,
        envKeys: entry.envKeys,
        guidance: entry.guidance ?? entry.instructions ?? null,
      })),
    }, null, 2));
    return 0;
  }

  // Fail closed before any surface starts: a runtime target that cannot run on
  // this workstation must never look like a partially started session.
  for (const entry of plan) {
    const appRoot = path.join(REPO_ROOT, entry.appRoot);
    if (!fs.existsSync(appRoot)) {
      throw new Error(`${entry.surface.label} surface root is missing at ${appRoot}.`);
    }
    if (entry.kind === 'vite' && !fs.existsSync(path.join(appRoot, 'vite.config.ts'))) {
      throw new Error(`${entry.surface.label} surface is missing vite.config.ts at ${appRoot}.`);
    }
    if (entry.kind === 'mini-program'
      && !fs.existsSync(path.join(appRoot, 'scripts', 'build-runtime.mjs'))) {
      throw new Error(`${entry.surface.label} surface is missing scripts/build-runtime.mjs at ${appRoot}.`);
    }
    if (entry.kind === 'flutter') {
      assertFlutterDevice(device);
      if (!fs.existsSync(path.join(appRoot, 'env', `sdkwork.${ONLINE_PROFILE_ID}.json`))) {
        throw new Error(
          `${entry.surface.label} surface is missing ${resolveFlutterProfileFile()} at ${appRoot}; `
          + 'run `pnpm workflow:materialize-client-env` to materialize the selected profile first.',
        );
      }
      if (!commandExists('flutter')) {
        throw new Error('Flutter is not on PATH; install the Flutter SDK or select another --architecture.');
      }
    }
    if (entry.kind === 'manual') {
      throw new Error(
        `${entry.surface.label} has no automatable local runner in this repository. ${entry.guidance}`,
      );
    }
  }
  if (!options['allow-unreachable']) {
    await assertEdgeReachable(edgeOrigin);
  } else {
    try {
      await assertEdgeReachable(edgeOrigin);
    } catch (error) {
      console.warn(`[sdkwork-agents-prod] warning: ${error instanceof Error ? error.message : String(error)}`);
    }
  }

  const children = [];
  const longRunning = [];
  let stopping = false;
  const ownedBindings = plan
    .filter((entry) => entry.kind === 'vite')
    .map((entry) => ({ host: '127.0.0.1', port: entry.port }));
  const sessionBase = {
    profileId: ONLINE_PROFILE_ID,
    ...(oem ? { oemKey: oem.key, oemDomain: oem.domain, edgeOrigin: oem.edgeOrigin } : {}),
    runtimeTarget: plan.length === 1
      ? plan[0].surface.id
      : (plan.every((entry) => entry.kind === 'vite') ? 'browser' : 'mixed'),
    ownedBindings,
    surfaces: plan.map((entry) => entry.surface.id),
  };
  const writeCurrentSession = () => writeSession({
    ...sessionBase,
    childPids: children.map((child) => child.pid).filter((pid) => Number.isInteger(pid) && pid > 0),
  });

  const heartbeat = setInterval(writeCurrentSession, SESSION_HEARTBEAT_MS);
  heartbeat.unref();

  const shutdown = async (code, reason) => {
    if (stopping) return;
    stopping = true;
    clearInterval(heartbeat);
    if (reason) {
      const write = code === 0 ? console.log : console.error;
      write(`[sdkwork-agents-prod] ${reason}`);
    }
    await Promise.allSettled(children.map((child) => stopChild(child)));
    clearSession();
    process.exitCode = code;
    process.exit(code);
  };
  process.on('SIGINT', () => { void shutdown(0); });
  process.on('SIGTERM', () => { void shutdown(0); });

  for (const entry of plan) {
    const surfaceRoot = path.join(REPO_ROOT, entry.appRoot);
    if (entry.kind === 'mini-program') {
      // One-shot: generate the runtime env for the selected edge, then leave the
      // preview to the platform devtools (APP_ONLINE_DEV_SPEC.md §4).
      const exitCode = await new Promise((resolve) => {
        const builder = spawn(entry.runner.command, entry.runner.args, {
          cwd: surfaceRoot,
          env: { ...process.env, ...entry.env },
          shell: false,
          stdio: 'inherit',
          windowsHide: true,
        });
        builder.once('error', () => resolve(1));
        builder.once('exit', (code) => resolve(code ?? 1));
      });
      if (exitCode !== 0) {
        await shutdown(1, `${entry.surface.label} runtime env build failed with code ${exitCode}.`);
        return 0;
      }
      console.log(
        `[sdkwork-agents-prod] ${entry.surface.label}: runtime env generated for ${edgeOrigin} `
        + `(${entry.appRoot})`,
      );
      if (entry.instructions) {
        console.log(`[sdkwork-agents-prod] ${entry.surface.label}: ${entry.instructions}`);
      }
      continue;
    }
    const invocation = entry.kind === 'vite' && entry.runner.command === 'pnpm'
      ? pnpmInvocation(entry.runner.args)
      : {
        command: entry.runner.command,
        args: entry.runner.args,
        shell: entry.kind === 'vite' ? false : process.platform === 'win32',
      };
    const child = spawn(invocation.command, invocation.args, {
      cwd: surfaceRoot,
      env: { ...process.env, ...entry.env },
      shell: invocation.shell,
      stdio: 'inherit',
      windowsHide: true,
    });
    children.push(child);
    longRunning.push(entry);
    child.once('error', (error) => {
      void shutdown(1, `${entry.surface.label} surface failed to start: ${error.message}`);
    });
    child.once('exit', async (code, signal) => {
      if (stopping) return;
      // A reclaimer (for example a POSIX `pnpm stop`) may remove the session
      // record right after killing the child; that is a clean stop, not a
      // failure. On Windows the reclaimer force-kills this supervisor tree, so
      // this branch only matters for the graceful paths.
      clearInterval(heartbeat);
      await new Promise((resolve) => setTimeout(resolve, 300));
      if (stopping) return;
      if (!fs.existsSync(sessionFilePath())) {
        void shutdown(0, `${entry.surface.label} surface stopped by pnpm stop`);
        return;
      }
      void shutdown(code === 0 ? 0 : 1, signal
        ? `${entry.surface.label} surface exited from signal ${signal}`
        : `${entry.surface.label} surface exited with code ${code}`);
    });
  }
  writeCurrentSession();

  console.log(
    `[sdkwork-agents-prod] profile ${ONLINE_PROFILE_ID} `
    + `runtimeTarget=${sessionBase.runtimeTarget} edge=${edgeOrigin}`,
  );
  console.log(
    '[sdkwork-agents-prod] credential: committed public application access token '
    + '(SaaS isolation only); log in interactively against the online IAM',
  );
  for (const entry of plan) {
    if (entry.rendererOrigin) {
      console.log(`[sdkwork-agents-prod] ${entry.surface.label} surface: ${entry.rendererOrigin} (${entry.appRoot})`);
    } else if (entry.kind === 'flutter') {
      console.log(`[sdkwork-agents-prod] ${entry.surface.label} surface: flutter run (${entry.appRoot})`);
    } else {
      console.log(`[sdkwork-agents-prod] ${entry.surface.label} surface: prepared (${entry.appRoot})`);
    }
  }
  if (sameOriginFanout) {
    console.warn(
      '[sdkwork-agents-prod] same-origin fan-out fallback is on: the browser uses the renderer '
      + `origin and the dev server forwards API prefixes to ${edgeOrigin}.`,
    );
  } else if (plan.some((entry) => entry.kind === 'vite')) {
    const rendererOrigins = plan
      .filter((entry) => entry.kind === 'vite')
      .map((entry) => entry.rendererOrigin)
      .join(', ');
    console.log(`[sdkwork-agents-prod] API base: ${browserApiOrigin || edgeOrigin} (cloud-style)`);
    console.log(
      `[sdkwork-agents-prod] the deployed edge must allow these local origins in its debug CORS `
      + `allow-list: ${rendererOrigins}`,
    );
  } else {
    console.log(
      `[sdkwork-agents-prod] API edge ${edgeOrigin} injected into `
      + `${plan.map((entry) => entry.surface.id).join(', ')} runtime env`,
    );
  }
  if (longRunning.length === 0) {
    clearSession();
    console.log(
      '[sdkwork-agents-prod] no long-running local surface was started; '
      + 'open the platform devtools for the prepared runtime target.',
    );
    return 0;
  }
  console.log('[sdkwork-agents-prod] press Ctrl+C or run `pnpm stop` to reclaim this session');

  // Stay resident as the session supervisor: the child 'exit' handlers and the
  // SIGINT/SIGTERM handlers own termination and session cleanup.
  await new Promise(() => {
    setInterval(() => {}, 60_000);
  });
  return 0;
}

const invokedPath = process.argv[1] ? path.resolve(process.argv[1]) : '';
if (invokedPath === path.resolve(fileURLToPath(import.meta.url))) {
  try {
    process.exitCode = await main(process.argv.slice(2));
  } catch (error) {
    console.error(`error: ${error instanceof Error ? error.message : String(error)}`);
    process.exitCode = 1;
  }
}
