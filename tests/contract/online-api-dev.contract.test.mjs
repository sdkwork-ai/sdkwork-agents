import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import {
  DEV_API_PROXY_PREFIXES,
  DEV_SERVER_WATCH_IGNORED,
  createDevApiProxy,
  resolveDevApiProxyTarget,
} from '../../tools/dev-server-config.mjs';
import {
  ONLINE_DEVELOPMENT_SURFACES,
  createOnlineRendererEnv,
  normalizeOnlineEdgeOrigin,
  resolveDeclaredDevEdges,
  resolveRendererBaseUrl,
  resolveSelectedSurfaces,
  selectDeclaredDevEdge,
} from '../../scripts/agents-online-dev.mjs';

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');

function read(relativePath) {
  return readFileSync(path.join(repoRoot, relativePath), 'utf8');
}

function readEnv(relativePath) {
  return Object.fromEntries(
    read(relativePath)
      .split(/\r?\n/u)
      .map((line) => line.trim())
      .filter((line) => line && !line.startsWith('#'))
      .map((line) => {
        const separator = line.indexOf('=');
        return [line.slice(0, separator), line.slice(separator + 1)];
      }),
  );
}

test('prod is the governed online-API development surface', () => {
  const manifest = JSON.parse(read('package.json'));
  const prod = String(manifest.scripts?.prod ?? '');
  assert.match(prod, /scripts\/agents-online-dev\.mjs/u);
  assert.match(prod, /--deployment-profile cloud/u);
  assert.match(prod, /--environment production/u);
  assert.doesNotMatch(prod, /--database/u);
  // `pnpm dev` must stay the transparent standalone default.
  assert.equal(manifest.scripts?.dev, 'pnpm dev:standalone');
});

test('cloud.production declares the online dev edge and renderer ports', () => {
  const profile = readEnv('etc/topology/cloud.production.env');
  assert.equal(profile.SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET, 'https://api.birdcoder.com');
  assert.equal(profile.SDKWORK_AGENTS_PC_INTERNAL_DEV_PORT, String(ONLINE_DEVELOPMENT_SURFACES.pc.defaultPort));
  assert.equal(profile.SDKWORK_AGENTS_H5_INTERNAL_DEV_PORT, String(ONLINE_DEVELOPMENT_SURFACES.h5.defaultPort));

  const declared = resolveDeclaredDevEdges(profile);
  assert.equal(declared.defaultOrigin, 'https://api.birdcoder.com');
  assert.ok(declared.allowed.includes('https://api.sdkwork.com'));
});

test('a profile without a declared dev edge fails closed', () => {
  assert.throws(() => resolveDeclaredDevEdges({}), /must declare SDKWORK_AGENTS_WEB_DEV_API_PROXY_TARGET/u);
});

test('only domain-only HTTPS edges are accepted', () => {
  assert.equal(normalizeOnlineEdgeOrigin('https://api.birdcoder.com'), 'https://api.birdcoder.com');
  assert.equal(normalizeOnlineEdgeOrigin('https://api.birdcoder.com/'), 'https://api.birdcoder.com');
  for (const rejected of [
    'http://api.birdcoder.com',
    'https://api.birdcoder.com:8443',
    'https://api.birdcoder.com/app/v3/api',
    'https://127.0.0.1',
    'https://localhost',
    'https://user:secret@api.birdcoder.com',
    'api.birdcoder.com',
  ]) {
    assert.throws(() => normalizeOnlineEdgeOrigin(rejected), /domain-only HTTPS origin|must use HTTPS|must not carry|not loopback/u, rejected);
  }
});

test('--api-origin may only confirm a declared edge', () => {
  const declared = { defaultOrigin: 'https://api.birdcoder.com', allowed: ['https://api.birdcoder.com'] };
  assert.equal(selectDeclaredDevEdge({ declared }), 'https://api.birdcoder.com');
  assert.equal(
    selectDeclaredDevEdge({ requested: 'https://api.birdcoder.com/', declared }),
    'https://api.birdcoder.com',
  );
  assert.throws(
    () => selectDeclaredDevEdge({ requested: 'https://evil.example.com', declared }),
    /is not declared by cloud\.production/u,
  );
});

test('architecture selects every shipped runtime surface', () => {
  assert.deepEqual(resolveSelectedSurfaces(undefined).map((surface) => surface.id), ['pc']);
  assert.deepEqual(resolveSelectedSurfaces('h5').map((surface) => surface.id), ['h5']);
  assert.deepEqual(
    resolveSelectedSurfaces('all').map((surface) => surface.id),
    ['pc', 'h5', 'mini-program', 'flutter'],
    'all selects every automated runner and skips the manual HarmonyOS target',
  );
  assert.throws(() => resolveSelectedSurfaces('desktop'), /--architecture must be one of/u);
});

test('same-origin fan-out keeps the renderer document local', () => {
  const rendererOrigin = 'http://127.0.0.1:5324';
  assert.equal(resolveRendererBaseUrl({ crossOrigin: '', rendererOrigin }), rendererOrigin);
  assert.equal(
    resolveRendererBaseUrl({ crossOrigin: 'https://api.birdcoder.com', rendererOrigin }),
    'https://api.birdcoder.com',
  );

  const env = createOnlineRendererEnv({
    surface: ONLINE_DEVELOPMENT_SURFACES.pc,
    baseUrl: rendererOrigin,
    edgeOrigin: 'https://api.birdcoder.com',
  });
  assert.equal(env.SDKWORK_DEV_API_PROXY_TARGET, 'https://api.birdcoder.com');
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APPLICATION_PUBLIC_HTTP_URL, rendererOrigin);
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APP_API_BASE_URL, `${rendererOrigin}/app/v3/api`);
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APPBASE_APP_API_BASE_URL, rendererOrigin);
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_ENVIRONMENT, 'production');
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_PROFILE_ID, 'cloud.production');
  // The renderer process env carries no credential: the selected profile's
  // committed public application token reaches the document through the Vite
  // plugin, exactly like the deployed bundle.
  assert.equal(env.SDKWORK_ACCESS_TOKEN, undefined);
  assert.equal(env.SDKWORK_DEPLOYMENT_PROFILE, 'cloud');
  assert.equal(env.SDKWORK_ENVIRONMENT, 'production');
  // The deployed edge itself must never leak into the browser-visible base URLs
  // of the fan-out mode: that is what keeps the document same-origin. Only the
  // server-side proxy target is allowed to carry it.
  for (const [key, value] of Object.entries(env)) {
    if (!key.startsWith('VITE_')) {
      continue;
    }
    assert.doesNotMatch(String(value), /api\.birdcoder\.com/u, key);
  }

  const h5Env = createOnlineRendererEnv({
    surface: ONLINE_DEVELOPMENT_SURFACES.h5,
    baseUrl: 'http://127.0.0.1:5325',
    edgeOrigin: 'https://api.birdcoder.com',
  });
  assert.equal(h5Env.VITE_SDKWORK_AGENTS_H5_BACKEND_API_BASE_URL, 'http://127.0.0.1:5325/backend/v3/api');
  assert.equal(h5Env.VITE_SDKWORK_AGENTS_H5_APPBASE_LOGIN_URL, 'http://127.0.0.1:5325');
});

test('cross-origin mode points the renderer at the declared edge', () => {
  const env = createOnlineRendererEnv({
    surface: ONLINE_DEVELOPMENT_SURFACES.pc,
    baseUrl: 'https://api.birdcoder.com',
    edgeOrigin: 'https://api.birdcoder.com',
  });
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APPLICATION_PUBLIC_HTTP_URL, 'https://api.birdcoder.com');
  assert.equal(env.VITE_SDKWORK_AGENTS_PC_APP_API_BASE_URL, 'https://api.birdcoder.com/app/v3/api');
});

test('the dev server fans the agent API prefixes out to the selected edge', () => {
  assert.ok(DEV_API_PROXY_PREFIXES.includes('/app/v3/api'));
  assert.ok(DEV_API_PROXY_PREFIXES.includes('/backend/v3/api'));
  // Atomic-write siblings must never be watched: a locked one kills the server.
  assert.ok(DEV_SERVER_WATCH_IGNORED.includes('**/*.TMP'));
  assert.ok(DEV_SERVER_WATCH_IGNORED.includes('**/*~RF*'));

  // Without an override the standalone loopback gateway stays the target.
  assert.equal(resolveDevApiProxyTarget({}), 'http://127.0.0.1:8095');
  assert.equal(
    resolveDevApiProxyTarget({ SDKWORK_DEV_API_PROXY_TARGET: 'https://api.birdcoder.com' }),
    'https://api.birdcoder.com',
  );
  assert.throws(
    () => resolveDevApiProxyTarget({ SDKWORK_DEV_API_PROXY_TARGET: 'https://api.birdcoder.com/app' }),
    /without credentials, path, query, or fragment/u,
  );

  const proxy = createDevApiProxy({ SDKWORK_DEV_API_PROXY_TARGET: 'https://api.birdcoder.com' });
  for (const prefix of DEV_API_PROXY_PREFIXES) {
    assert.equal(proxy[prefix].target, 'https://api.birdcoder.com');
    assert.equal(proxy[prefix].changeOrigin, true);
    assert.equal(proxy[prefix].secure, true);
  }
});

test('both browser surfaces wire the shared fan-out proxy', () => {
  for (const relativePath of [
    'apps/sdkwork-agents-pc/vite.config.ts',
    'apps/sdkwork-agents-h5/vite.config.ts',
  ]) {
    const config = read(relativePath);
    assert.match(config, /from '\.\.\/\.\.\/tools\/dev-server-config\.mjs'/u);
    assert.match(config, /proxy: createDevApiProxy\(\)/u);
  }
});
