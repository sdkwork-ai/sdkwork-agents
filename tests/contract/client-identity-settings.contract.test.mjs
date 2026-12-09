import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

/**
 * Identity + settings composition contract
 * (`APP_IDENTITY_SETTINGS_COMPOSITION_SPEC.md` sections 2, 3 and 5).
 *
 * These assertions lock the *active* wiring of every client root: the platform
 * package is mounted, the app-local implementation is gone, and the app keeps no
 * second preference store. They are source-level checks because the platform
 * engines are external packages; behavior is covered by each root's own test
 * suite (`flutter test`, mini program runtime contract, H5 package tests).
 */

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");

function read(relativePath) {
  const absolute = path.join(root, relativePath);
  assert.ok(fs.existsSync(absolute), `${relativePath} must exist`);
  return fs.readFileSync(absolute, "utf8");
}

const H5_IDENTITY_FORM = /type\s*=\s*["']password["']/u;
const IDENTITY_CONTEXT = /(login|sign-?in|sign-?up|register|verification|验证码|登录|注册)/iu;

function collectSourceFiles(relativeRoot, extensions, files = []) {
  const absoluteRoot = path.join(root, relativeRoot);
  if (!fs.existsSync(absoluteRoot)) return files;
  for (const entry of fs.readdirSync(absoluteRoot, { withFileTypes: true })) {
    if (entry.name === "node_modules" || entry.name === "dist" || entry.name === ".dart_tool") continue;
    const absolute = path.join(absoluteRoot, entry.name);
    if (entry.isDirectory()) {
      collectSourceFiles(path.relative(root, absolute), extensions, files);
      continue;
    }
    if (extensions.some((extension) => entry.name.endsWith(extension))) files.push(absolute);
  }
  return files;
}

test("H5 mounts the platform IAM login surface instead of an app-local login form", () => {
  const gate = read("apps/sdkwork-agents-h5/src/components/AuthGate.tsx");
  assert.match(gate, /@sdkwork\/iam-h5-auth/u, "AuthGate must consume the IAM H5 package");
  assert.match(gate, /SdkworkIamH5AuthLoginSurface/u, "AuthGate must render the platform login surface");

  const offenders = collectSourceFiles("apps/sdkwork-agents-h5/src", [".tsx", ".ts"]).filter(
    (file) => {
      const text = fs.readFileSync(file, "utf8");
      return IDENTITY_CONTEXT.test(text) && H5_IDENTITY_FORM.test(text);
    },
  );
  assert.deepEqual(
    offenders.map((file) => path.relative(root, file)),
    [],
    "the H5 root must not define an application-local identity credential form",
  );
});

test("H5 设置中心 renders the platform center and the app keeps no bespoke screen", () => {
  const app = read("apps/sdkwork-agents-h5/src/App.tsx");
  assert.match(app, /AgentsSettingsCenter/u, "the settings route must render the platform adapter");
  assert.doesNotMatch(app, /<SettingsScreen/u, "the app-local settings screen must not be mounted");

  const center = read("apps/sdkwork-agents-h5/src/settings/AgentsSettingsCenter.tsx");
  assert.match(center, /@sdkwork\/settings-mobile-react/u);
  assert.match(center, /SdkworkSettingsMobile/u);
  assert.match(center, /createAgentsH5SettingsRuntime/u);
});

test("H5 theme has one source: the platform appearance.theme value", () => {
  const theme = read("apps/sdkwork-agents-h5/src/bootstrap/theme.ts");
  assert.match(theme, /appearance\.theme|AGENTS_H5_THEME_SETTING_ID/u);
  assert.doesNotMatch(theme, /sdkwork_agents_h5_theme/u, "the legacy theme key must be gone");
});

test("PC opens the platform settings center and owns no local appearance/language controls", () => {
  const layout = read("apps/sdkwork-agents-pc/src/components/WorkbenchLayout.tsx");
  assert.match(layout, /AgentsSettingsCenter/u, "the workbench must mount the platform center");
  assert.match(layout, /sdkwork-agents-open-settings/u);

  const center = read("apps/sdkwork-agents-pc/src/settings/AgentsSettingsCenter.tsx");
  assert.match(center, /@sdkwork\/settings-pc-react/u);
  assert.match(center, /SdkworkSettingsCenter/u);

  const modal = read(
    "apps/sdkwork-agents-pc/packages/sdkwork-agents-pc-chat/src/components/SettingsModal.tsx",
  );
  assert.doesNotMatch(modal, /setTheme\(/u, "the playground modal must not own a theme control");
  assert.doesNotMatch(modal, /handleLanguageChange/u, "the playground modal must not own a language control");
  assert.match(modal, /sdkwork-agents-open-settings/u);
});

test("小程序 settings page uses the platform binding and writes no legacy preference key", () => {
  const page = read("apps/sdkwork-agents-mini-program/src/pages/settings/index.js");
  assert.match(page, /createAgentsMpSettingsBinding/u);
  assert.match(page, /createAgentsMpSettingsRuntime/u);
  assert.doesNotMatch(
    page,
    /AGENTS_MP_THEME_STORAGE_KEY|AGENTS_MP_LOCALE_STORAGE_KEY|sdkwork-agents-mp:theme/iu,
    "the settings page must not keep an application-local preference store",
  );

  const platformStores = read(
    "apps/sdkwork-agents-mini-program/src/bootstrap/platformStores.ts",
  );
  assert.match(platformStores, /readAgentsMpPlatformSettingValue/u);
  assert.doesNotMatch(
    platformStores,
    /readStoredString\(AGENTS_MP_THEME_STORAGE_KEY\)/u,
    "the theme class must come from the platform settings value",
  );
});

test("Flutter settings page renders the platform screen and bootstrap reads platform values", () => {
  const stack = read("apps/sdkwork-agents-flutter-mobile/lib/app/stack_pages.dart");
  assert.match(stack, /SdkworkSettingsScreen/u);
  assert.match(stack, /agentsPlatformSettings\(\)/u);

  const runtime = read("apps/sdkwork-agents-flutter-mobile/lib/bootstrap/runtime.dart");
  assert.match(runtime, /agentsPlatformLocaleTag|agentsPlatformThemeMode/u);

  const platformSettings = read(
    "apps/sdkwork-agents-flutter-mobile/lib/bootstrap/platform_settings.dart",
  );
  assert.match(platformSettings, /sdkwork_settings_flutter/u);
  assert.match(platformSettings, /SdkworkSettingsQuery/u);

  const pubspec = read("apps/sdkwork-agents-flutter-mobile/pubspec.yaml");
  assert.match(pubspec, /sdkwork_settings_flutter:/u);
});
