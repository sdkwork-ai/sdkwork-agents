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
import fs from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { parseArgs } from 'node:util';
import { fileURLToPath } from 'node:url';

import {
  canonicalRepositoryRoot,
  createTopologyRuntime,
  loadTopologySpec,
  removeRuntimeStateFile,
  resolveRepositoryRuntimeStateDirectory,
  writePrivateJsonAtomically,
} from '@sdkwork/app-topology';
const REPO_ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const ONLINE_PROFILE_ID = 'cloud.production';
const ONLINE_DEPLOYMENT_PROFILE = 'cloud';
const ONLINE_ENVIRONMENT = 'production';
const EDGE_ORIGIN_ENV = 'SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET';
const EDGE_ORIGIN_LIST_ENV = 'SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS';
const SESSION_HEARTBEAT_MS = 2000;
const EDGE_ORIGIN_PATTERN = /^https:\/\/[a-z0-9-]+(?:\.[a-z0-9-]+)+\/?$/u;
const LOOPBACK_HOSTNAMES = new Set(['localhost', '127.0.0.1', '0.0.0.0', '[::1]', '::1']);

/** Browser surfaces `--architecture` can select. */
export const ONLINE_DEVELOPMENT_SURFACES = Object.freeze({
  pc: Object.freeze({
    id: 'pc',
    label: 'PC',
    appRoot: 'apps/sdkwork-agents-pc',
    portEnv: 'SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT',
    defaultPort: 5324,
    envPrefix: 'VITE_SDKWORK_AGENTS_PC',
  }),
  h5: Object.freeze({
    id: 'h5',
    label: 'H5',
    appRoot: 'apps/sdkwork-agents-h5',
    portEnv: 'SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT',
    defaultPort: 5325,
    envPrefix: 'VITE_SDKWORK_AGENTS_H5',
  }),
});

function fail(message) {
  throw new Error(message);
}

function readSurfacePorts(profileEnv, overrides = {}) {
  const ports = {};
  for (const surface of Object.values(ONLINE_DEVELOPMENT_SURFACES)) {
    const raw = overrides[surface.id] ?? profileEnv[surface.portEnv] ?? surface.defaultPort;
    const port = Number(raw);
    if (!Number.isInteger(port) || port < 1 || port > 65535) {
      throw new Error(`${surface.portEnv} must be an integer TCP port between 1 and 65535, got ${raw}.`);
    }
    ports[surface.id] = port;
  }
  return ports;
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
  const token = String(value ?? 'pc').trim().toLowerCase();
  if (token === 'all') {
    return Object.values(ONLINE_DEVELOPMENT_SURFACES);
  }
  const surface = ONLINE_DEVELOPMENT_SURFACES[token];
  if (!surface) {
    throw new Error(`--architecture must be pc, h5, or all, got ${value}.`);
  }
  return [surface];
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
 * No credential is embedded: the deployed renderer carries none either
 * (`IAM_CREDENTIAL_ENTRY_SPEC.md` §4 only lets a development renderer receive a
 * bootstrap token), so the surface logs in interactively against the online IAM
 * exactly like the production bundle.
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

function parseCli(argv) {
  // `pnpm prod -- --architecture h5` forwards the separator itself because the
  // script is a direct `node` invocation, not a `pnpm run` delegation.
  const args = argv.filter((token) => token !== '--');
  const { values } = parseArgs({
    args,
    options: {
      architecture: { type: 'string' },
      'client-architecture': { type: 'string' },
      'api-origin': { type: 'string' },
      'browser-api-origin': { type: 'string' },
      port: { type: 'string' },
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
    'api-origin': values['api-origin'],
    'browser-api-origin': values['browser-api-origin'],
    port,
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
  if (execPath && /\.(?:cjs|mjs|js)$/u.test(execPath)) {
    return { command: process.execPath, args: [execPath, ...args], shell: false };
  }
  const pnpm = process.platform === 'win32' ? 'pnpm.cmd' : 'pnpm';
  return { command: pnpm, args, shell: process.platform === 'win32' };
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
    '  --architecture <pc|h5|all>       browser surface to start (default: pc)',
    `  --api-origin <https origin>      declared fan-out edge (default: first ${EDGE_ORIGIN_ENV})`,
    '  --browser-api-origin <https origin>',
    '                                   call the edge directly from the browser (cross-origin exception)',
    '  --port <port>                    override the selected renderer port (single surface only)',
    '  --dry-run                        print the resolved plan without starting a server',
    '  --allow-unreachable              start the renderer even when /healthz fails',
    '',
    'The command always runs deployment profile cloud and environment production against an',
    'edge the cloud.production topology profile declares. Stop it with `pnpm stop`.',
  ].join('\n'));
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
  const declared = resolveDeclaredDevEdges(profileEnv);
  const edgeOrigin = selectDeclaredDevEdge({
    requested: options['api-origin'],
    declared,
    flag: '--api-origin',
  });
  const browserApiOrigin = options['browser-api-origin']
    ? selectDeclaredDevEdge({
      requested: options['browser-api-origin'],
      declared,
      flag: '--browser-api-origin',
    })
    : '';

  const surfaces = resolveSelectedSurfaces(options.architecture);
  if (options.port !== undefined && surfaces.length !== 1) {
    throw new Error('--port is valid only when a single browser surface is selected.');
  }
  const ports = readSurfacePorts(profileEnv, options.port === undefined
    ? {}
    : { [surfaces[0].id]: options.port });

  const plan = surfaces.map((surface) => {
    const rendererOrigin = `http://127.0.0.1:${ports[surface.id]}`;
    const baseUrl = resolveRendererBaseUrl({ crossOrigin: browserApiOrigin, rendererOrigin });
    return {
      surface,
      port: ports[surface.id],
      rendererOrigin,
      baseUrl,
      env: createOnlineRendererEnv({
        surface,
        baseUrl,
        edgeOrigin,
      }),
    };
  });

  if (options['dry-run']) {
    console.log(JSON.stringify({
      profileId: ONLINE_PROFILE_ID,
      edgeOrigin,
      browserApiOrigin: browserApiOrigin || null,
      mode: browserApiOrigin ? 'cross-origin-browser-base' : 'same-origin-dev-server-fan-out',
      surfaces: plan.map((entry) => ({
        id: entry.surface.id,
        appRoot: entry.surface.appRoot,
        port: entry.port,
        rendererOrigin: entry.rendererOrigin,
        baseUrl: entry.baseUrl,
        envKeys: Object.keys(entry.env).sort(),
      })),
    }, null, 2));
    return 0;
  }

  for (const entry of plan) {
    const appRoot = path.join(REPO_ROOT, entry.surface.appRoot);
    if (!fs.existsSync(path.join(appRoot, 'vite.config.ts'))) {
      throw new Error(`${entry.surface.label} surface is missing vite.config.ts at ${appRoot}.`);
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
  let stopping = false;

  const heartbeat = setInterval(() => {
    writeSession({
      profileId: ONLINE_PROFILE_ID,
      runtimeTarget: 'browser',
      ownedBindings: plan.map((entry) => ({ host: '127.0.0.1', port: entry.port })),
      childPids: children.map((child) => child.pid).filter((pid) => Number.isInteger(pid) && pid > 0),
      surfaces: plan.map((entry) => entry.surface.id),
    });
  }, SESSION_HEARTBEAT_MS);
  heartbeat.unref();

  const shutdown = async (code, reason) => {
    if (stopping) return;
    stopping = true;
    clearInterval(heartbeat);
    if (reason) console.error(`[sdkwork-agents-prod] ${reason}`);
    await Promise.allSettled(children.map((child) => stopChild(child)));
    clearSession();
    process.exitCode = code;
    process.exit(code);
  };
  process.on('SIGINT', () => { void shutdown(0); });
  process.on('SIGTERM', () => { void shutdown(0); });

  for (const entry of plan) {
    const invocation = pnpmInvocation([
      'exec', 'vite',
      '--host', '127.0.0.1',
      '--port', String(entry.port),
      '--strictPort',
      '--mode', ONLINE_PROFILE_ID,
    ]);
    const child = spawn(invocation.command, invocation.args, {
      cwd: path.join(REPO_ROOT, entry.surface.appRoot),
      env: { ...process.env, ...entry.env },
      shell: invocation.shell,
      stdio: 'inherit',
      windowsHide: true,
    });
    children.push(child);
    child.once('error', (error) => {
      void shutdown(1, `${entry.surface.label} renderer failed to start: ${error.message}`);
    });
    child.once('exit', (code, signal) => {
      if (stopping) return;
      void shutdown(code === 0 ? 0 : 1, signal
        ? `${entry.surface.label} renderer exited from signal ${signal}`
        : `${entry.surface.label} renderer exited with code ${code}`);
    });
  }
  writeSession({
    profileId: ONLINE_PROFILE_ID,
    runtimeTarget: 'browser',
    ownedBindings: plan.map((entry) => ({ host: '127.0.0.1', port: entry.port })),
    childPids: children.map((child) => child.pid).filter((pid) => Number.isInteger(pid) && pid > 0),
    surfaces: plan.map((entry) => entry.surface.id),
  });

  console.log(`[sdkwork-agents-prod] profile ${ONLINE_PROFILE_ID} runtimeTarget=browser edge=${edgeOrigin}`);
  console.log(
    '[sdkwork-agents-prod] credential: none embedded (same as the deployed renderer); '
    + 'log in interactively against the online IAM',
  );
  for (const entry of plan) {
    console.log(`[sdkwork-agents-prod] ${entry.surface.label} surface: ${entry.rendererOrigin} (${entry.surface.appRoot})`);
  }
  if (browserApiOrigin) {
    console.warn(
      `[sdkwork-agents-prod] warning: cross-origin browser API mode is on (${browserApiOrigin}). `
      + 'This is an explicit exception to PNPM_SCRIPT_SPEC §3.1: the deployed gateway must allow the '
      + `local renderer origins in its CORS allow-list, otherwise every API call fails preflight.`,
    );
  } else {
    console.log(`[sdkwork-agents-prod] API fan-out: renderer same-origin / -> ${edgeOrigin} (server-side proxy)`);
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
