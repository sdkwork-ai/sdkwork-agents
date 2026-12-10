/**
 * Dev-server configuration shared by the PC and H5 Vite surfaces.
 *
 * Two concerns live here because both surfaces must stay identical:
 *
 * 1. **API fan-out.** `PNPM_SCRIPT_SPEC.md` §3.1 keeps a local development
 *    document same-origin and reaches a deployed edge through the dev server
 *    (server-side fan-out) instead of a cross-origin browser base URL. The
 *    selected edge is carried by the development process (`pnpm prod`) as
 *    `SDKWORK_DEV_API_PROXY_TARGET`; the surfaces only translate it into their
 *    proxy table. Without the variable the historical `pnpm dev` behavior is
 *    kept: the standalone agent gateway on loopback.
 *
 * 2. **Watch policy.** Editors and agents write atomically through rename
 *    siblings (`package.json~RF4e6e163.TMP`, `*.tmp`, `*.tmpdir/`). Watching a
 *    locked sibling makes the Windows file watcher throw `EBUSY` and kills the
 *    dev server, so the watcher only follows real sources.
 */

/** API path prefixes the agent clients call on the edge. */
export const DEV_API_PROXY_PREFIXES = Object.freeze([
  '/app/v3/api',
  '/backend/v3/api',
  '/agent/v3/api',
  '/gateway/v3/api',
  '/healthz',
  '/livez',
  '/readyz',
]);

/** Atomic-write and swap artifacts the file watcher must never follow. */
export const DEV_SERVER_WATCH_IGNORED = Object.freeze([
  '**/*.tmpdir/**',
  '**/*.tmp',
  '**/*.TMP',
  '**/*~RF*',
  '**/~$*',
  '**/.*.swp',
]);

const DEFAULT_DEV_API_PROXY_TARGET = 'http://127.0.0.1:8095';

/**
 * Resolve the dev-server fan-out target.
 *
 * The value must be an absolute credential-free HTTP(S) origin: a proxy target
 * is a server-side destination, never a path-bearing client base URL.
 *
 * @param {Record<string, string | undefined>} [env] process environment.
 * @returns {string} normalized origin.
 */
export function resolveDevApiProxyTarget(env = process.env) {
  const raw = String(env.SDKWORK_DEV_API_PROXY_TARGET ?? '').trim();
  if (!raw) {
    return DEFAULT_DEV_API_PROXY_TARGET;
  }
  let parsed;
  try {
    parsed = new URL(raw);
  } catch {
    throw new Error('SDKWORK_DEV_API_PROXY_TARGET must be an absolute HTTP(S) origin.');
  }
  if (
    (parsed.protocol !== 'http:' && parsed.protocol !== 'https:')
    || parsed.username !== ''
    || parsed.password !== ''
    || parsed.pathname !== '/'
    || parsed.search !== ''
    || parsed.hash !== ''
  ) {
    throw new Error('SDKWORK_DEV_API_PROXY_TARGET must be an absolute HTTP(S) origin without credentials, path, query, or fragment.');
  }
  return parsed.origin;
}

/**
 * Build a Vite `server.proxy` table that fans every agent API prefix out to the
 * selected edge.
 *
 * @param {Record<string, string | undefined>} [env] process environment.
 * @returns {Record<string, { target: string, changeOrigin: boolean, secure: boolean, ws: boolean }>} proxy table.
 */
export function createDevApiProxy(env = process.env) {
  const target = resolveDevApiProxyTarget(env);
  const secure = target.startsWith('https:');
  return Object.fromEntries(
    DEV_API_PROXY_PREFIXES.map((prefix) => [
      prefix,
      { target, changeOrigin: true, secure, ws: true },
    ]),
  );
}
