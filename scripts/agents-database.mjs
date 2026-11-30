#!/usr/bin/env node

import { spawnSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import process from 'node:process';
import { fileURLToPath } from 'node:url';

import { createTopologyRuntime, loadTopologySpec } from '@sdkwork/app-topology';
import { ensureRustToolchain } from './rust-toolchain.mjs';

const supportedCommands = new Set([
  'plan',
  'init',
  'migrate',
  'seed',
  'status',
  'drift',
  'drift-check',
  'verify',
  'bootstrap',
]);
/**
 * Commands that must cover every locale the release ships. A deployment that
 * seeds only its default locale serves an English catalog with no English
 * display names or personas, so `init`/`bootstrap`/`seed` expand to the whole
 * manifest unless the caller narrowed the run with `--locale`.
 */
const localeCommands = new Set(['init', 'bootstrap', 'seed']);
const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const seedManifestPath = path.join(repoRoot, 'database/seeds/seed.manifest.json');

/** Locales the seed manifest declares, in manifest order. */
function manifestLocales() {
  const manifest = JSON.parse(readFileSync(seedManifestPath, 'utf8'));
  const locales = Object.keys(manifest.localeSets ?? {});
  if (locales.length === 0) throw new Error('seed.manifest.json declares no locale sets');
  return locales;
}

/**
 * The locale the caller narrowed the run to, when present.
 * @param args - command flags.
 * @returns the locale tag or undefined.
 */
function requestedLocale(args) {
  const index = args.indexOf('--locale');
  return index === -1 ? undefined : args[index + 1];
}

/**
 * Drop `--locale <tag>` so a per-locale invocation passes only the rest.
 * @param args - command flags.
 * @returns the remaining flags.
 */
function withoutLocale(args) {
  const out = [];
  for (let index = 0; index < args.length; index += 1) {
    if (args[index] === '--locale') {
      index += 1;
      continue;
    }
    out.push(args[index]);
  }
  return out;
}

function main() {
  const command = process.argv[2];
  if (!supportedCommands.has(command)) {
    throw new Error(`Unsupported Agents database command: ${command ?? '<missing>'}.`);
  }
  const commandArgs = process.argv.slice(3);

  const topology = createTopologyRuntime(
    loadTopologySpec(path.join(repoRoot, 'specs/topology.spec.json')),
    repoRoot,
  );
  const env = ensureRustToolchain({
    cwd: repoRoot,
    env: topology.resolveIamDevEnv(process.env, { stdout: process.stdout }),
  });
  const cargo = process.platform === 'win32' ? 'cargo.exe' : 'cargo';

  /** Run one lifecycle command and fail the script on a non-zero exit. */
  const runCli = (args) => {
    const result = spawnSync(
      cargo,
      [
        'run',
        '--manifest-path',
        path.resolve(repoRoot, '../sdkwork-database/Cargo.toml'),
        '-p',
        'sdkwork-database-cli',
        '--',
        '--app-root',
        repoRoot,
        ...args,
      ],
      { cwd: repoRoot, env, stdio: 'inherit', windowsHide: true },
    );
    if (result.error) throw result.error;
    if (result.status !== 0) {
      throw new Error(`sdkwork-database-cli ${args.join(' ')} exited with code ${result.status ?? 1}.`);
    }
  };

  if (!localeCommands.has(command)) {
    runCli([command, ...commandArgs]);
    return;
  }

  const seedFlags = withoutLocale(commandArgs);
  const locales = requestedLocale(commandArgs) === undefined
    ? manifestLocales()
    : [requestedLocale(commandArgs)];

  // `init` creates the schema plus the ops history tables, `bootstrap` starts
  // from an existing schema; both then seed every declared locale, so a fresh
  // database and an upgraded one converge on the same catalog.
  if (command === 'init') runCli(['init', ...seedFlags]);
  if (command === 'bootstrap') runCli(['migrate', ...seedFlags]);
  for (const locale of locales) {
    runCli(['seed', '--locale', locale, ...seedFlags]);
  }
}

try {
  main();
} catch (error) {
  console.error(error instanceof Error ? error.message : String(error));
  process.exitCode = 1;
}
