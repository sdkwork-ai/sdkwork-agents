import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import {
  ONLINE_DEVELOPMENT_SURFACES,
  assertFlutterDevice,
  buildOnlineDevPlan,
  createFlutterRunArgs,
  createMiniProgramBuildArgs,
  createOnlineRendererEnv,
  normalizeOnlineEdgeOrigin,
  resolveAgentsOemPlan,
  resolveDeclaredDevEdges,
  resolveFlutterProfileFile,
  resolveSelectedSurfaces,
  selectDeclaredDevEdge,
} from '../scripts/agents-online-dev.mjs';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const EDGE = 'https://api.birdcoder.com';

function read(relativePath) {
  return readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

test('the surface registry declares every shipped client runtime', () => {
  const ids = Object.keys(ONLINE_DEVELOPMENT_SURFACES);
  for (const id of ['pc', 'h5', 'mini-program', 'flutter', 'harmony']) {
    assert.ok(ids.includes(id), `surface registry must declare ${id}`);
  }
  assert.equal(ONLINE_DEVELOPMENT_SURFACES.pc.kind, 'vite');
  assert.equal(ONLINE_DEVELOPMENT_SURFACES.h5.kind, 'vite');
  assert.equal(ONLINE_DEVELOPMENT_SURFACES['mini-program'].kind, 'mini-program');
  assert.equal(ONLINE_DEVELOPMENT_SURFACES.flutter.kind, 'flutter');
  assert.equal(ONLINE_DEVELOPMENT_SURFACES.harmony.kind, 'manual');
});

test('architecture selection covers ids, browser, and all', () => {
  assert.deepEqual(resolveSelectedSurfaces(undefined).map((surface) => surface.id), ['pc']);
  assert.deepEqual(
    resolveSelectedSurfaces('browser').map((surface) => surface.id),
    ['pc', 'h5'],
  );
  assert.deepEqual(
    resolveSelectedSurfaces('all').map((surface) => surface.id),
    ['pc', 'h5', 'mini-program', 'flutter'],
    'all must skip manual targets so their guidance is never silently skipped',
  );
  assert.deepEqual(
    resolveSelectedSurfaces('pc,h5').map((surface) => surface.id),
    ['pc', 'h5'],
    'a comma-separated list selects exactly the requested surfaces',
  );
  assert.deepEqual(
    resolveSelectedSurfaces('browser,mini-program').map((surface) => surface.id),
    ['pc', 'h5', 'mini-program'],
  );
  assert.deepEqual(
    resolveSelectedSurfaces('pc,pc,h5').map((surface) => surface.id),
    ['pc', 'h5'],
    'duplicate selections collapse to one surface per runtime target',
  );
  assert.throws(
    () => resolveSelectedSurfaces('watch'),
    /--architecture must be one of/u,
  );
  assert.throws(
    () => resolveSelectedSurfaces('pc,watch'),
    /comma-separated list/u,
  );
});

test('edge origins stay domain-only and are confirmed against the declaration', () => {
  assert.equal(normalizeOnlineEdgeOrigin(EDGE), EDGE);
  for (const invalid of [
    'http://api.birdcoder.com',
    'https://127.0.0.1',
    'https://api.birdcoder.com:8443',
    'https://api.birdcoder.com/app',
    'https://user:pass@api.birdcoder.com',
  ]) {
    assert.throws(() => normalizeOnlineEdgeOrigin(invalid), /must/u, invalid);
  }

  const declared = resolveDeclaredDevEdges({
    SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET: EDGE,
    SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGETS: `${EDGE},https://api.sdkwork.com`,
  });
  assert.deepEqual(declared, {
    defaultOrigin: EDGE,
    allowed: [EDGE, 'https://api.sdkwork.com'],
  });
  assert.throws(
    () => selectDeclaredDevEdge({ requested: 'https://api.example.com', declared }),
    /not declared by cloud\.production/u,
  );
  assert.throws(
    () => resolveDeclaredDevEdges({}),
    /must declare SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET/u,
  );
});

test('OEM online dev resolves birdcoder.com and isolates the PC/H5 surface configs and tokens', () => {
  const resolved = resolveAgentsOemPlan({
    oemDomain: 'birdcoder.com',
    profileEnv: {
      SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT: '5324',
      SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT: '5325',
    },
  });
  assert.equal(resolved.oem.key, 'birdcoder');
  assert.equal(resolved.oem.domain, 'birdcoder.com');
  assert.equal(resolved.edgeOrigin, EDGE);
  assert.deepEqual(resolved.plan.map((entry) => entry.surface.id), ['pc', 'h5']);
  assert.equal(resolved.oem.surfaceConfigs.pc, 'etc/oem/birdcoder/config/birdcoder.com/birdcoder.com.sdkwork-agents-pc.cloud.production.env');
  assert.equal(resolved.oem.surfaceConfigs.h5, 'etc/oem/birdcoder/config/birdcoder.com/birdcoder.com.sdkwork-agents-h5.cloud.production.env');
  const [pc, h5] = resolved.plan;
  assert.equal(pc.env.VITE_SDKWORK_OEM, 'birdcoder');
  assert.equal(pc.env.VITE_SDKWORK_PRIMARY_DOMAIN, 'birdcoder.com');
  assert.equal(pc.env.VITE_SDKWORK_AGENTS_PLATFORM_API_GATEWAY_HTTP_URL, EDGE);
  assert.equal(h5.env.VITE_SDKWORK_OEM, 'birdcoder');
  assert.equal(h5.env.VITE_SDKWORK_PRIMARY_DOMAIN, 'birdcoder.com');
  const appId = (entry) => JSON.parse(Buffer.from(
    entry.env.SDKWORK_ACCESS_TOKEN.split('.')[1],
    'base64url',
  ).toString('utf8')).app_id;
  assert.notEqual(appId(pc), appId(h5));
  assert.throws(
    () => resolveAgentsOemPlan({
      oemDomain: 'missing-oem.example',
      profileEnv: {
        SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT: '5324',
        SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT: '5325',
      },
    }),
    /does not resolve|not declared|no OEM binding/u,
  );
});

test('browser env keeps the edge as the API target for same-origin fan-out', () => {
  const env = createOnlineRendererEnv({
    surface: ONLINE_DEVELOPMENT_SURFACES.pc,
    baseUrl: 'http://127.0.0.1:5324',
    edgeOrigin: EDGE,
  });
  assert.equal(env.SDKWORK_DEV_API_PROXY_TARGET, EDGE);
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APP_API_BASE_URL, 'http://127.0.0.1:5324/app/v3/api');
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APPBASE_APP_API_BASE_URL, 'http://127.0.0.1:5324');
  assert.equal(env.SDKWORK_DEPLOYMENT_PROFILE, 'cloud');
  assert.equal(env.SDKWORK_ENVIRONMENT, 'production');
  assert.equal(
    env.VITE_SDKWORK_AGENTS_PC_APPLICATION_PUBLIC_HTTP_URL,
    'http://127.0.0.1:5324',
    'the deployed domain must not reach a browser-visible base',
  );
});

test('non-browser surfaces inject the same edge through their own channel', () => {
  assert.deepEqual(
    createMiniProgramBuildArgs({ edgeOrigin: EDGE }),
    [
      'scripts/build-runtime.mjs',
      '--deployment-profile', 'cloud',
      '--environment', 'production',
      '--api-origin', EDGE,
    ],
  );

  const flutterArgs = createFlutterRunArgs({ edgeOrigin: EDGE, device: 'windows' });
  assert.deepEqual(flutterArgs.slice(0, 3), ['run', '-d', 'windows']);
  const profileFileArg = `--dart-define-from-file=${resolveFlutterProfileFile()}`;
  assert.ok(flutterArgs.includes(profileFileArg));
  assert.ok(
    flutterArgs.indexOf(profileFileArg) < flutterArgs.indexOf(
      `--dart-define=SDKWORK_AGENTS_APP_API_BASE_URL=${EDGE}/app/v3/api`,
    ),
    'the committed profile file must be passed before the edge override',
  );
  assert.ok(flutterArgs.includes(`--dart-define=SDKWORK_AGENTS_APP_API_BASE_URL=${EDGE}/app/v3/api`));
  assert.ok(flutterArgs.includes('--dart-define=SDKWORK_ENVIRONMENT=production'));
  assert.ok(flutterArgs.includes('--dart-define=SDKWORK_DEPLOYMENT_PROFILE=cloud'));
  assert.ok(flutterArgs.includes('--dart-define=SDKWORK_PROFILE_ID=cloud.production'));
  assert.throws(() => assertFlutterDevice(''), /needs a device/u);
  assert.doesNotThrow(() => assertFlutterDevice('windows'));
});

test('the plan wires every surface without starting a tool', () => {
  const plan = buildOnlineDevPlan({
    surfaces: resolveSelectedSurfaces('all'),
    ports: { pc: 5324, h5: 5325 },
    edgeOrigin: EDGE,
    device: 'windows',
  });
  assert.deepEqual(plan.map((entry) => entry.kind), ['vite', 'vite', 'mini-program', 'flutter']);

  const [pc, h5, miniProgram, flutter] = plan;
  assert.equal(pc.port, 5324);
  assert.equal(h5.port, 5325);
  assert.equal(pc.mode, 'cloud-edge-base');
  assert.equal(pc.baseUrl, EDGE, 'browser API base must be the deployed edge by default');
  assert.equal(
    pc.env.VITE_SDKWORK_AGENTS_PC_APP_API_BASE_URL,
    `${EDGE}/app/v3/api`,
    'cloud-style debugging must use the deployed API base, not the local renderer',
  );
  assert.equal(pc.runner.command, process.execPath);
  assert.ok(pc.runner.args[0].endsWith(path.join('vite', 'bin', 'vite.js')));
  assert.ok(pc.runner.args.includes('--mode'));
  assert.ok(pc.envKeys.includes('SDKWORK_DEV_API_PROXY_TARGET'));
  assert.ok(miniProgram.runner.args.includes('--api-origin'));
  assert.ok(miniProgram.runner.args.includes(EDGE));
  assert.match(miniProgram.instructions, /devtools/u);
  assert.equal(flutter.runner.command, 'flutter');
  assert.ok(flutter.runner.args.includes('run'));
  assert.ok(
    flutter.envKeys.includes(`dart-define-from-file:${resolveFlutterProfileFile()}`),
    'the Flutter plan must declare the committed profile token carrier',
  );

  const harmony = buildOnlineDevPlan({
    surfaces: [ONLINE_DEVELOPMENT_SURFACES.harmony],
    ports: {},
    edgeOrigin: EDGE,
  })[0];
  assert.equal(harmony.runner, null);
  assert.match(harmony.guidance, /DevEco/u);
});

test('same-origin fan-out remains an explicit fallback', () => {
  const [fanout] = buildOnlineDevPlan({
    surfaces: [ONLINE_DEVELOPMENT_SURFACES.pc],
    ports: { pc: 5324 },
    edgeOrigin: EDGE,
    sameOriginFanout: true,
  });
  assert.equal(fanout.mode, 'same-origin-dev-server-fan-out');
  assert.equal(fanout.baseUrl, 'http://127.0.0.1:5324');
  assert.equal(
    fanout.env.VITE_SDKWORK_AGENTS_PC_APP_API_BASE_URL,
    'http://127.0.0.1:5324/app/v3/api',
  );
  assert.equal(fanout.env.SDKWORK_DEV_API_PROXY_TARGET, EDGE);
});

test('the mini program generator accepts the online dev edge override', () => {
  const generator = read('apps/sdkwork-agents-mini-program/scripts/build-runtime.mjs');
  assert.match(generator, /"api-origin"/u);
  assert.match(generator, /SDKWORK_AGENTS_APP_API_BASE_URL = `\$\{onlineDevEdgeOrigin\}\/app\/v3\/api`/u);
  assert.match(generator, /onlineDevEdgeOrigin/u);
});

test('the online dev contract document is declared', () => {
  const doc = read('docs/online-dev-contract.md');
  for (const token of ['pnpm prod', 'SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET', 'mini-program', 'flutter', 'harmony']) {
    assert.ok(doc.includes(token), `online dev contract must mention ${token}`);
  }
});

test('every client root initializes the committed public application access token', () => {
  for (const [client, file] of [
    ['pc', 'apps/sdkwork-agents-pc/vite.config.ts'],
    ['h5', 'apps/sdkwork-agents-h5/vite.config.ts'],
  ]) {
    const source = read(file);
    assert.match(
      source,
      /createSdkworkPublicApplicationAccessTokenVitePlugin/u,
      `${client} must inject the committed public application access token for every lifecycle`,
    );
    assert.match(
      source,
      /env\.SDKWORK_ACCESS_TOKEN/u,
      `${client} must read SDKWORK_ACCESS_TOKEN from the selected per-scope env file`,
    );
  }

  const miniProgramApp = read('apps/sdkwork-agents-mini-program/src/app.js');
  assert.match(
    miniProgramApp,
    /runtimeEnv\.SDKWORK_ACCESS_TOKEN/u,
    'the mini program must initialize from the generated runtime env token',
  );
  assert.match(
    miniProgramApp,
    /sdkworkAccessToken \?\? this\.globalData\.sdkworkBootstrapAccessToken/u,
    'the mini program must fall back to the public token before a session exists',
  );

  const flutterProfile = JSON.parse(
    read(`apps/sdkwork-agents-flutter-mobile/${resolveFlutterProfileFile()}`),
  );
  assert.equal(flutterProfile.SDKWORK_PROFILE_ID, 'cloud.production');
  assert.ok(
    typeof flutterProfile.SDKWORK_ACCESS_TOKEN === 'string'
    && flutterProfile.SDKWORK_ACCESS_TOKEN.split('.').length === 3,
    'the Flutter cloud.production profile must carry the committed public token',
  );

  const miniProgramProfile = JSON.parse(
    read('apps/sdkwork-agents-mini-program/config/mini-program/runtime-env.cloud.production.json'),
  );
  assert.ok(
    typeof miniProgramProfile.SDKWORK_ACCESS_TOKEN === 'string'
    && miniProgramProfile.SDKWORK_ACCESS_TOKEN.split('.').length === 3,
    'the mini program cloud.production runtime env must carry the committed public token',
  );
});
