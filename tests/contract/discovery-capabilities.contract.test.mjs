import assert from "node:assert/strict";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";

/**
 * Discovery capability contract.
 *
 * Authority: `specs/discovery-capabilities.spec.json`,
 * `specs/client-page-parity.spec.json`, and
 * `APP_CLIENT_ARCHITECTURE_ALIGNMENT_SPEC.md` section 7.
 *
 * The 发现 hub is navigation composition only. Every capability must own a
 * concrete package on each client root and a four-segment route identity that
 * the client's route registry declares as a source literal.
 */

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..", "..");
const contract = JSON.parse(
  readFileSync(path.join(root, "specs", "discovery-capabilities.spec.json"), "utf8"),
);
const parity = JSON.parse(
  readFileSync(path.join(root, "specs", "client-page-parity.spec.json"), "utf8"),
);

const CLIENT_KEYS = ["pc", "h5", "miniProgram", "flutter"];

const CLIENT_REGISTRIES = {
  pc: "apps/sdkwork-agents-pc/src/components/workbenchPages.ts",
  h5: "apps/sdkwork-agents-h5/packages/sdkwork-agents-h5-shell/src/routeRegistry.ts",
  miniProgram:
    "apps/sdkwork-agents-mini-program/packages/sdkwork-agents-mp-shell/src/navigation/routeRegistry.ts",
  flutter:
    "apps/sdkwork-agents-flutter-mobile/packages/sdkwork_agents_flutter_mobile_shell/lib/src/navigation/route_ids.dart",
};

const CLIENT_PACKAGE_ROOTS = {
  pc: "apps/sdkwork-agents-pc/packages",
  h5: "apps/sdkwork-agents-h5/packages",
  miniProgram: "apps/sdkwork-agents-mini-program/packages",
  flutter: "apps/sdkwork-agents-flutter-mobile/packages",
};

function toDirectoryName(packageName) {
  return packageName.startsWith("@sdkwork/")
    ? `sdkwork-${packageName.slice("@sdkwork/".length)}`
    : packageName;
}

test("the contract declares the four discovery capabilities with aligned identities", () => {
  assert.equal(contract.kind, "sdkwork.discovery-capabilities");
  assert.equal(contract.application, "sdkwork-agents");
  assert.equal(contract.hub.routeId, "app.agents.discover.index");
  assert.equal(contract.capabilities.length, 4);

  const keys = new Set();
  for (const capability of contract.capabilities) {
    assert.ok(!keys.has(capability.key), `${capability.key} is declared twice`);
    keys.add(capability.key);
    const segments = capability.routeId.split(".");
    assert.equal(segments.length, 4, `${capability.routeId} must have four segments`);
    assert.equal(segments[0], "app");
    assert.equal(segments[1], "agents");
    assert.equal(segments[2], capability.key.replace(/s$/u, ""), `${capability.routeId} capability segment`);
    assert.ok(capability.sdkFamily.endsWith("-app-sdk"), `${capability.key} must name an app SDK family`);
    assert.ok(capability.sdkMethods.length > 0, `${capability.key} must name its read SDK methods`);
    for (const clientKey of CLIENT_KEYS) {
      assert.ok(capability.packages[clientKey], `${capability.key} needs a ${clientKey} package`);
    }
  }
  assert.deepEqual([...keys].sort(), ["connector", "expert", "knowledge", "skill"]);
});

test("the page-parity contract declares every discovery route id for every client", () => {
  const ids = new Set(parity.pages.map((page) => page.id));
  assert.ok(ids.has(contract.hub.routeId), "the hub route id must be declared");
  for (const capability of contract.capabilities) {
    assert.ok(ids.has(capability.routeId), `${capability.routeId} must be declared in parity`);
  }
});

test("the hub declares ordered groups with 灵感 first and 知识库 second", () => {
  assert.ok(Array.isArray(contract.groups), "the hub must declare ordered groups");
  assert.deepEqual(
    contract.groups.map((group) => group.key),
    ["inspiration", "knowledge", "capabilities"],
  );
  for (const group of contract.groups) {
    assert.ok(group.titleKey.length > 0, `${group.key} needs a titleKey`);
    assert.ok(group.entryKeys.length > 0, `${group.key} needs at least one entry`);
  }
  const groupedEntries = contract.groups.flatMap((group) => group.entryKeys);
  assert.deepEqual(
    [...groupedEntries].sort(),
    ["connector", "expert", "inspiration", "knowledge", "skill"],
    "every hub entry appears in exactly one group",
  );
});

test("every client route registry declares each capability route id as a source literal", () => {
  for (const clientKey of CLIENT_KEYS) {
    const registryPath = path.join(root, CLIENT_REGISTRIES[clientKey]);
    assert.ok(existsSync(registryPath), `${registryPath} must exist`);
    const source = readFileSync(registryPath, "utf8");
    assert.ok(source.includes(contract.hub.routeId), `${clientKey} registry is missing ${contract.hub.routeId}`);
    for (const capability of contract.capabilities) {
      assert.ok(
        source.includes(capability.routeId),
        `${clientKey} registry is missing ${capability.routeId}`,
      );
    }
  }
});

test("every declared capability package exists on its client root", () => {
  for (const capability of contract.capabilities) {
    for (const clientKey of CLIENT_KEYS) {
      const packageName = capability.packages[clientKey];
      const directory = path.join(
        root,
        CLIENT_PACKAGE_ROOTS[clientKey],
        toDirectoryName(packageName),
      );
      if (clientKey === "flutter") {
        // Flutter packages are pub packages; pubspec.yaml is the manifest.
        const manifestPath = path.join(directory, "pubspec.yaml");
        assert.ok(existsSync(manifestPath), `${packageName} pubspec.yaml must exist`);
        const manifest = readFileSync(manifestPath, "utf8");
        assert.match(manifest, new RegExp(`^name:\\s*${packageName}\\s*$`, "mu"), `${directory} package name`);
      } else {
        const manifestPath = path.join(directory, "package.json");
        assert.ok(existsSync(manifestPath), `${packageName} package.json must exist`);
        const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
        assert.equal(manifest.name, packageName, `${directory} package name`);
      }
    }
  }
});

test("every client ships a discovery hub entry", () => {
  const hubSources = {
    pc: ["apps/sdkwork-agents-pc/src/components/DiscoverView.tsx"],
    h5: ["apps/sdkwork-agents-h5/src/components/DiscoverHub.tsx"],
    miniProgram: ["apps/sdkwork-agents-mini-program/src/pages/discover/index.js"],
    flutter: [
      "apps/sdkwork-agents-flutter-mobile/lib/app/tab_hosts.dart",
    ],
  };
  for (const clientKey of CLIENT_KEYS) {
    const source = hubSources[clientKey]
      .map((relativePath) => {
        const absolute = path.join(root, relativePath);
        return existsSync(absolute) ? readFileSync(absolute, "utf8") : "";
      })
      .join("\n");
    assert.ok(source.length > 0, `${clientKey} must declare a discovery hub source`);
    assert.ok(
      source.includes(contract.hub.routeId) ||
        source.includes(contract.hub.titleKey) ||
        source.includes("发现") ||
        source.includes("Discover"),
      `${clientKey} hub must render the discovery entry surface`,
    );
  }
});
