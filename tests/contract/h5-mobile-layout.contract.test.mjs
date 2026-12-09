import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

/**
 * H5 mobile layout contract.
 *
 * The H5 root is a phone-width application shell. On a phone the document must
 * not scroll (the shell owns `100dvh` and each page owns one inner scroller), no
 * scrollbar chrome may be visible, and the platform settings center must fill the
 * route viewport so its own body is the only scroller
 * (`APP_MOBILE_REACT_UI_SPEC.md` mobile layout rules,
 * `APP_IDENTITY_SETTINGS_COMPOSITION_SPEC.md` section 3).
 */

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");

function read(relativePath) {
  const absolute = path.join(root, relativePath);
  assert.ok(fs.existsSync(absolute), `${relativePath} must exist`);
  return fs.readFileSync(absolute, "utf8");
}

test("the H5 document never scrolls and hides scrollbar chrome", () => {
  const css = read("apps/sdkwork-agents-h5/src/index.css");
  assert.match(css, /html,\s*body\s*\{[^}]*overflow:\s*hidden/u);
  assert.match(css, /scrollbar-width:\s*none/u);
  assert.match(css, /\*::-webkit-scrollbar\s*\{[^}]*display:\s*none/u);
  assert.doesNotMatch(
    css,
    /::-webkit-scrollbar-thumb/u,
    "no styled scrollbar may remain in the mobile root",
  );
});

test("scroll containers keep momentum scrolling and do not chain into the shell", () => {
  const css = read("apps/sdkwork-agents-h5/src/index.css");
  assert.match(css, /-webkit-overflow-scrolling:\s*touch/u);
  assert.match(css, /overscroll-behavior:\s*contain/u);
  assert.match(css, /min-height:\s*0/u);
});

test("the shell frame uses the dynamic viewport unit instead of a fixed screen height", () => {
  const app = read("apps/sdkwork-agents-h5/src/App.tsx");
  assert.match(app, /h-\[100dvh\]/u);
  assert.doesNotMatch(app, /\bh-screen\b/u);
});

test("the settings center fills the route viewport and owns the only scroller", () => {
  const center = read("apps/sdkwork-agents-h5/src/settings/AgentsSettingsCenter.tsx");
  assert.match(center, /className="flex min-h-0 flex-1 flex-col"/u);
  assert.match(center, /SdkworkSettingsMobile/u);
});

test("settings rows have no desktop-only custom scrollbar dependency", () => {
  const app = read("apps/sdkwork-agents-h5/src/App.tsx");
  assert.doesNotMatch(
    app,
    /custom-scrollbar/u,
    "the shell must not depend on a styled scrollbar class",
  );
});
