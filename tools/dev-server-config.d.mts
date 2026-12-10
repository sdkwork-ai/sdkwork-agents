/**
 * Types for `tools/dev-server-config.mjs`, consumed by the PC and H5 Vite
 * configs.
 */

export declare const DEV_API_PROXY_PREFIXES: readonly string[];

export declare const DEV_SERVER_WATCH_IGNORED: readonly string[];

export interface DevApiProxyOptions {
  readonly target: string;
  readonly changeOrigin: boolean;
  readonly secure: boolean;
  readonly ws: boolean;
}

export declare function resolveDevApiProxyTarget(
  env?: Record<string, string | undefined>,
): string;

export declare function createDevApiProxy(
  env?: Record<string, string | undefined>,
): Record<string, DevApiProxyOptions>;
