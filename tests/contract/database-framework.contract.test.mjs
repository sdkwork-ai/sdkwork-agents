import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import {
  cpSync,
  existsSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
} from "node:fs";
import os from "node:os";
import path from "node:path";
import test from "node:test";
import { fileURLToPath } from "node:url";
import { validateDatabaseFramework } from "../../../sdkwork-specs/tools/check-database-framework-standard.mjs";

const repoRoot = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "../..");

test("canonical database framework validator accepts the Agents contract", () => {
  const result = validateDatabaseFramework(repoRoot);

  assert.equal(result.skipped, false);
  assert.deepEqual(result.failures, []);
  assert.equal(result.ok, true);
});

test("agents database manifest declares one canonical PostgreSQL engine", () => {
  const manifest = JSON.parse(
    readFileSync(path.join(repoRoot, "database/database.manifest.json"), "utf8"),
  );
  assert.equal(manifest.schemaVersion, 2);
  assert.equal(manifest.databaseRole, "authoritative-server");
  assert.equal(manifest.moduleId, "agents");
  assert.deepEqual(manifest.engines, ["postgres"]);
  assert.equal(manifest.defaultEngine, "postgres");
  assert.deepEqual(manifest.tablePrefixes, ["ai_", "agent_"]);
  assert.equal(manifest.contractVersion, "7.11.0");
  assert.equal(manifest.baselineStrategy, "baseline-plus-migrations");
  assert.equal(
    manifest.lifecycle.autoMigrate,
    false,
    "authoritative startup must not execute pending migrations implicitly",
  );
  assert.equal(
    manifest.baselineAnchorTable,
    "ai_agent_category",
    "the pre-launch completion anchor must be created only after the complete Agents baseline",
  );
  assert.equal(manifest.paths.contract, "contract/schema.yaml");
  assert.equal(
    existsSync(
      path.join(repoRoot, "database/ddl/baseline/sqlite/0001_agents_baseline.sql"),
    ),
    false,
    "Agents must not retain a partial SQLite schema beside its PostgreSQL authority",
  );
  assert.equal(
    existsSync(path.join(repoRoot, "database/migrations/sqlite/README.md")),
    false,
    "Agents must not advertise an inactive SQLite migration path",
  );
});

test("agents database contract is materialized without placeholders", () => {
  const schemaPath = path.join(repoRoot, "database/contract/schema.yaml");
  const schema = readFileSync(schemaPath, "utf8");
  assert.doesNotMatch(schema, /<module-id>/);
  assert.match(schema, /table_prefix: ai_/u);
  assert.match(schema, /contract_version: 7\.11\.0/u);
  assert.match(
    schema,
    /ddl_authority: ddl\/baseline\/postgres\/0001_agents_baseline\.sql/u,
  );
  assert.equal((schema.match(/lifecycle_status: expanding/gu) ?? []).length, 0);
  assert.equal((schema.match(/lifecycle_status: active/gu) ?? []).length, 58);
  assert.equal(
    (schema.match(/- \[document, documents\]/gu) ?? []).length,
    2,
    "agent and project composition contracts must both declare document/documents",
  );
  assert.match(
    schema,
    /- module: sdkwork-documents\s+columns: \[target_ref, target_version_ref\]/u,
    "Documents must be declared as an external reference owner",
  );

  const registry = JSON.parse(
    readFileSync(path.join(repoRoot, "database/contract/table-registry.json"), "utf8"),
  );
  assert.equal(registry.contractVersion, "7.11.0");
  assert.equal(registry.tables.length, 58);
  assert.ok(
    registry.tables.every((entry) => entry.lifecycle_status === "active"),
    "every current Agents table must be active in the contract registry",
  );
});

test("PostgreSQL baseline plus ordered migrations exactly match the 58-table contract registry", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const baselineTables = Array.from(
    baseline.matchAll(/CREATE TABLE IF NOT EXISTS ((?:ai_|agent_)[a-z_]+)/giu),
    (match) => match[1],
  );
  // `baseline-plus-migrations` reaches its contract by applying the baseline
  // and then every ordered post-baseline migration, so the registry must cover
  // the union of both DDL authorities.
  const migrationRoot = path.join(repoRoot, "database/migrations/postgres");
  const migrationTables = readdirSync(migrationRoot)
    .filter((fileName) => fileName.endsWith(".up.sql"))
    .sort()
    .flatMap((fileName) =>
      Array.from(
        readFileSync(path.join(migrationRoot, fileName), "utf8").matchAll(
          /CREATE TABLE IF NOT EXISTS ((?:ai_|agent_)[a-z_]+)/giu,
        ),
        (match) => match[1],
      ),
    );
  const registry = JSON.parse(
    readFileSync(path.join(repoRoot, "database/contract/table-registry.json"), "utf8"),
  );
  const registryTables = registry.tables.map((entry) => entry.table_name);
  const completionAnchor = JSON.parse(
    readFileSync(path.join(repoRoot, "database/database.manifest.json"), "utf8"),
  ).baselineAnchorTable;

  assert.deepEqual(
    [...new Set([...baselineTables, ...migrationTables])].sort(),
    [...registryTables].sort(),
  );
  assert.ok(
    baselineTables.includes(completionAnchor),
    "the pre-launch baseline completion anchor must still be created by the greenfield baseline",
  );
  assert.ok(
    registryTables.includes(completionAnchor),
    "the table registry must include the pre-launch baseline completion anchor",
  );
  assert.doesNotMatch(
    baseline,
    /\bai_(?:coding_session|agent_message|agent_chat_turn|chat_conversation|chat_message)\b/iu,
  );
  assert.doesNotMatch(baseline, /\bim_[a-z_]+\b/iu);
});

test("agent project and execution table names close across every persistence authority", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const schema = readFileSync(
    path.join(repoRoot, "database/contract/schema.yaml"),
    "utf8",
  );
  const persistence = [
    "crates/sdkwork-intelligence-agents-service/src/persistence.rs",
    "crates/sdkwork-intelligence-agents-service/src/persistence/sql.rs",
  ]
    .map((relativePath) => readFileSync(path.join(repoRoot, relativePath), "utf8"))
    .join("\n");
  const registry = JSON.parse(
    readFileSync(path.join(repoRoot, "database/contract/table-registry.json"), "utf8"),
  );
  const registeredTables = new Set(
    registry.tables.map((entry) => entry.table_name),
  );
  const aggregateTables = [
    "ai_agent_workspace",
    "ai_agent_project",
    "ai_agent_project_composition_slot",
    "ai_agent_session",
    "ai_agent_session_runtime_binding",
    "ai_agent_turn",
    "ai_agent_session_item",
    "ai_agent_interaction",
    "ai_agent_session_checkpoint",
    "ai_agent_composition_slot",
  ];

  assert.ok(
    registry.tables.every(
      (entry) =>
        entry.table_name === "ai_agent" ||
        entry.table_name.startsWith("ai_agent_") ||
        entry.table_name.startsWith("ai_expert_") ||
        entry.table_name === "agent_visibility_policy",
    ),
    "Agents registry must use only the registered ai_agent/ai_expert namespaces plus the agent visibility policy authority",
  );
  for (const tableName of aggregateTables) {
    assert.ok(registeredTables.has(tableName), `${tableName} must be registered`);
    assert.match(
      baseline,
      new RegExp(`CREATE TABLE IF NOT EXISTS ${tableName}\\s*\\(`, "u"),
    );
    assert.match(schema, new RegExp(`^  - name: ${tableName}$`, "mu"));
    assert.match(
      persistence,
      new RegExp(`\\b(?:FROM|INTO|UPDATE)\\s+${tableName}\\b`, "u"),
      `${tableName} must be used by the Rust persistence authority`,
    );
  }
});

test("database materialization preserves authored semantic metadata and is stable", () => {
  const tempBase = path.resolve(os.tmpdir());
  const stagingRoot = mkdtempSync(
    path.join(tempBase, "sdkwork-agents-db-materializer-test-"),
  );
  const databaseRoot = path.join(stagingRoot, "database");
  const contractFiles = [
    "database.manifest.json",
    "contract/prefix-registry.json",
    "contract/schema.yaml",
    "contract/table-registry.json",
  ];

  try {
    cpSync(path.join(repoRoot, "database"), databaseRoot, { recursive: true });
    const before = Object.fromEntries(
      contractFiles.map((relativePath) => [
        relativePath,
        readFileSync(path.join(databaseRoot, relativePath), "utf8"),
      ]),
    );

    for (let attempt = 0; attempt < 2; attempt += 1) {
      const result = spawnSync(
        process.execPath,
        [
          path.join(
            repoRoot,
            "tools/database/materialize-agents-database-contract.mjs",
          ),
          "--root",
          stagingRoot,
        ],
        { cwd: repoRoot, encoding: "utf8" },
      );
      assert.equal(result.status, 0, `${result.stdout}\n${result.stderr}`);
    }

    for (const relativePath of contractFiles) {
      assert.equal(
        readFileSync(path.join(databaseRoot, relativePath), "utf8"),
        before[relativePath],
        `${relativePath} must remain byte-stable after materialization`,
      );
    }

    const registry = JSON.parse(before["contract/table-registry.json"]);
    assert.ok(
      registry.tables.every(
        (entry) =>
          entry.profile &&
          entry.write_owner &&
          entry.system_of_record === true &&
          entry.compliance_level &&
          entry.lifecycle_status,
      ),
      "materialization must preserve authored table ownership and profile metadata",
    );
  } finally {
    assert.equal(path.dirname(stagingRoot), tempBase);
    rmSync(stagingRoot, { recursive: true, force: true });
  }
});

test("composition slot enums and canonical module pairs stay aligned", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const expectedPairs = [
    ["memory", "memory"],
    ["knowledge", "knowledgebase"],
    ["skill", "skills"],
    ["prompt", "prompts"],
    ["drive", "drive"],
    ["document", "documents"],
    ["tool", "tools"],
    ["mcp", "mcp"],
  ];

  for (const contract of [
    {
      table: "ai_agent_composition_slot",
      kind: "ck_ai_agent_composition_slot_kind",
      module: "ck_ai_agent_composition_slot_module",
      pair: "ck_ai_agent_composition_slot_pair",
    },
    {
      table: "ai_agent_project_composition_slot",
      kind: "ck_ai_agent_project_slot_kind",
      module: "ck_ai_agent_project_slot_module",
      pair: "ck_ai_agent_project_slot_pair",
    },
  ]) {
    const tableSql = extractCreateTableSql(baseline, contract.table);
    const kindValues = extractSingleColumnCheckValues(tableSql, contract.kind);
    const moduleValues = extractSingleColumnCheckValues(tableSql, contract.module);
    const pairs = extractPairCheckValues(tableSql, contract.pair);

    assert.deepEqual(new Set(kindValues), new Set(expectedPairs.map(([kind]) => kind)));
    assert.deepEqual(
      new Set(moduleValues),
      new Set(expectedPairs.map(([, module]) => module)),
    );
    assert.deepEqual(new Set(pairs), new Set(expectedPairs.map((pair) => pair.join("/"))));
  }
});

test("pre-launch PostgreSQL contract is consolidated on the folded baseline", () => {
  const migrationRoot = path.join(repoRoot, "database/migrations/postgres");
  const activeMigrations = readdirSync(migrationRoot)
    .filter((fileName) => /\.(?:up|down)\.sql$/u.test(fileName))
    .sort();
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const canonicalLineageColumns = [
    "provider_session_id",
    "provider_session_tree_id",
    "provider_parent_session_id",
    "provider_forked_from_session_id",
  ];

  // The folded baseline is the only install authority. The ordered catch-up
  // set (database/migrations/postgres/README.md) exists solely to re-align
  // previously initialized shared development schemas and no-ops on fresh
  // baseline installs through IF NOT EXISTS.
  assert.deepEqual(
    activeMigrations,
    [
      "0001_agent_tool_configuration_asset.up.sql",
      "0002_organization_id_not_null.up.sql",
      "0003_agent_execution_host_and_session_placement.up.sql",
      "0004_agent_allowed_role_codes.down.sql",
      "0004_agent_allowed_role_codes.up.sql",
      "0005_agent_category.down.sql",
      "0005_agent_category.up.sql",
      "0006_agent_kind_runtime_and_category.down.sql",
      "0006_agent_kind_runtime_and_category.up.sql",
      "0007_agent_runtime_family_from_implementation.down.sql",
      "0007_agent_runtime_family_from_implementation.up.sql",
      "0008_agent_kind_distribution_constraints.down.sql",
      "0008_agent_kind_distribution_constraints.up.sql",
      "0009_builtin_chat_agent_tenant_visibility.up.sql",
      "0010_expert_catalog.down.sql",
      "0010_expert_catalog.up.sql",
      "0011_expert_market.down.sql",
      "0011_expert_market.up.sql",
      "0012_agent_category_taxonomy.down.sql",
      "0012_agent_category_taxonomy.up.sql",
      "0013_expert_team_coordinator_prompt.down.sql",
      "0013_expert_team_coordinator_prompt.up.sql",
      "0014_agent_visibility_policy.down.sql",
      "0014_agent_visibility_policy.up.sql",
      "0015_expert_collection_kind.down.sql",
      "0015_expert_collection_kind.up.sql",
      "0016_expert_team_allowed_role_codes.down.sql",
      "0016_expert_team_allowed_role_codes.up.sql",
      "0017_expert_catalog_read_indexes.down.sql",
      "0017_expert_catalog_read_indexes.up.sql",
      "0018_expert_catalog_translation.down.sql",
      "0018_expert_catalog_translation.up.sql",
      "0019_expert_catalog_read_model.down.sql",
      "0019_expert_catalog_read_model.up.sql",
      "0020_turn_department_snapshot.down.sql",
      "0020_turn_department_snapshot.up.sql",
      "0021_expert_team_avatar_uri.down.sql",
      "0021_expert_team_avatar_uri.up.sql",
      "0022_agent_visibility_policy_organization_scope.down.sql",
      "0022_agent_visibility_policy_organization_scope.up.sql",
      "0023_expert_public_market_publication.down.sql",
      "0023_expert_public_market_publication.up.sql",
      "0024_chat_payload_size_bounds.down.sql",
      "0024_chat_payload_size_bounds.up.sql",
      "0025_hot_payload_and_policy_audit_bounds.down.sql",
      "0025_hot_payload_and_policy_audit_bounds.up.sql",
      "0026_agent_audit_timestamp_completion.down.sql",
      "0026_agent_audit_timestamp_completion.up.sql",
      "0027_model_configuration_profile_timestamptz.down.sql",
      "0027_model_configuration_profile_timestamptz.up.sql",
      "0028_chat_list_keyset_indexes.down.sql",
      "0028_chat_list_keyset_indexes.up.sql",
      "0029_runtime_execution_organization_scope.down.sql",
      "0029_runtime_execution_organization_scope.up.sql",
      "0030_agents_list_keyset_indexes.down.sql",
      "0030_agents_list_keyset_indexes.up.sql",
      "0031_runtime_execution_detail.down.sql",
      "0031_runtime_execution_detail.up.sql",
      "0032_turn_streaming_detail.down.sql",
      "0032_turn_streaming_detail.up.sql",
      "0033_session_item_detail.down.sql",
      "0033_session_item_detail.up.sql",
      "0034_turn_input_queue_entry_detail.down.sql",
      "0034_turn_input_queue_entry_detail.up.sql",
      "0035_interaction_detail.down.sql",
      "0035_interaction_detail.up.sql",
      "0036_task_detail.down.sql",
      "0036_task_detail.up.sql",
      "0037_webhook_delivery_detail.down.sql",
      "0037_webhook_delivery_detail.up.sql",
      "0038_outbox_event_detail.down.sql",
      "0038_outbox_event_detail.up.sql",
      "0039_audit_event_detail.down.sql",
      "0039_audit_event_detail.up.sql",
      "0040_tool_configuration_detail.down.sql",
      "0040_tool_configuration_detail.up.sql",
      "0041_agent_version_detail.down.sql",
      "0041_agent_version_detail.up.sql",
      "0042_model_configuration_profile_detail.down.sql",
      "0042_model_configuration_profile_detail.up.sql",
      "0043_agents_reference_indexes.down.sql",
      "0043_agents_reference_indexes.up.sql",
      "0044_core_manifest_payload_bounds.down.sql",
      "0044_core_manifest_payload_bounds.up.sql",
      "0045_expert_catalog_payload_bounds.down.sql",
      "0045_expert_catalog_payload_bounds.up.sql",
      "0046_runtime_and_host_capabilities_bounds.down.sql",
      "0046_runtime_and_host_capabilities_bounds.up.sql",
      "0047_agent_growth.down.sql",
      "0047_agent_growth.up.sql",
      "0048_agent_automation.down.sql",
      "0048_agent_automation.up.sql",
    ],
    "pre-launch agents schema must be installed from the folded baseline plus the documented catch-up set",
  );
  for (const canonicalName of canonicalLineageColumns) {
    assert.match(baseline, new RegExp(`\\b${canonicalName}\\s+VARCHAR\\(256\\)`, "u"));
  }
  assert.match(
    baseline,
    /CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_agent_session_runtime_binding_provider_session/iu,
  );
  const interactionSql = extractCreateTableSql(baseline, "ai_agent_interaction");
  assert.match(interactionSql, /request_json\s+JSONB,/iu);
  assert.match(
    interactionSql,
    /CONSTRAINT\s+ck_ai_agent_interaction_kind\s+CHECK\s*\(kind\s+IN\s*\(0,\s*1,\s*2,\s*3\)\)/iu,
  );
  assert.match(
    interactionSql,
    /jsonb_typeof\(request_json\)\s*=\s*'object'/iu,
  );
});

test("chat list keyset indexes cover the default unfiltered orderings", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  for (const indexName of [
    "idx_ai_agent_session_tenant_created",
    "idx_ai_agent_turn_session_status_timeline",
    "idx_ai_agent_interaction_session_created",
    "idx_ai_agent_runtime_execution_agent_timeline",
  ]) {
    assert.match(
      baseline,
      new RegExp(`CREATE INDEX IF NOT EXISTS ${indexName}\\b`, "u"),
      `baseline must define ${indexName}`,
    );
  }
});

test("runtime execution identity and list indexes bind organization scope", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  assert.match(
    baseline,
    /CONSTRAINT\s+uk_ai_agent_runtime_execution\s+UNIQUE\s*\(\s*tenant_id,\s*organization_id,\s*agent_id,\s*execution_id\s*\)/iu,
  );
  assert.match(
    baseline,
    /CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_list\s+ON ai_agent_runtime_execution \(tenant_id, organization_id, agent_id, status, requested_at DESC, execution_id DESC\);/iu,
  );
  assert.match(
    baseline,
    /CREATE INDEX IF NOT EXISTS idx_ai_agent_runtime_execution_agent_timeline\s+ON ai_agent_runtime_execution \(tenant_id, organization_id, agent_id, requested_at DESC, execution_id DESC\);/iu,
  );
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0029_runtime_execution_organization_scope.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /DROP CONSTRAINT IF EXISTS uk_ai_agent_runtime_execution/u);
  assert.match(
    upMigration,
    /ADD CONSTRAINT uk_ai_agent_runtime_execution\s+UNIQUE \(tenant_id, organization_id, agent_id, execution_id\)/u,
  );
  assert.match(upMigration, /DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_list/u);
  assert.match(upMigration, /DROP INDEX IF EXISTS idx_ai_agent_runtime_execution_agent_timeline/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0029_runtime_execution_organization_scope.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /UNIQUE \(tenant_id, agent_id, execution_id\)/u);
});

test("agent list keyset indexes cover task, tool asset, host, and tool configuration orderings", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  for (const indexName of [
    "idx_ai_agent_task_tenant_created",
    "idx_ai_agent_task_tenant_agent_created",
    "idx_ai_agent_task_tenant_owner_created",
    "idx_ai_agent_tool_asset_scope_created",
    "idx_ai_agent_tool_asset_user_created",
    "idx_ai_agent_execution_host_scope_created",
    "idx_ai_agent_tool_configuration_scope_updated",
  ]) {
    assert.match(
      baseline,
      new RegExp(`CREATE INDEX IF NOT EXISTS ${indexName}\\b`, "u"),
      `baseline must define ${indexName}`,
    );
  }
  assert.doesNotMatch(baseline, /idx_ai_agent_tool_asset_tenant_user/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0030_agents_list_keyset_indexes.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /DROP INDEX IF EXISTS idx_ai_agent_tool_asset_tenant_user/u);
  assert.match(upMigration, /idx_ai_agent_task_tenant_created/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0030_agents_list_keyset_indexes.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /CREATE INDEX IF NOT EXISTS idx_ai_agent_tool_asset_tenant_user/u);
});

test("runtime execution payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_runtime_execution_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "runtime execution detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(\s*tenant_id, organization_id, agent_id, execution_id\s*\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(\s*tenant_id, organization_id, agent_id, execution_id\s*\)\s*REFERENCES ai_agent_runtime_execution \([\s\S]*?\) ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(input_payload_json::text\) <= 1048576/u);
  assert.match(block[0], /octet_length\(output_payload_json::text\) <= 1048576/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0031_runtime_execution_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /CREATE TABLE IF NOT EXISTS ai_agent_runtime_execution_detail/u);
  assert.match(upMigration, /INSERT INTO ai_agent_runtime_execution_detail/u);
  assert.match(upMigration, /FROM ai_agent_runtime_execution/u);
  assert.match(upMigration, /ON CONFLICT \(tenant_id, organization_id, agent_id, execution_id\) DO NOTHING/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0031_runtime_execution_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_runtime_execution_detail/u);
});

test("turn streaming checkpoint detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_turn_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "turn detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, turn_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, turn_id\)\s*REFERENCES ai_agent_turn \(tenant_id, organization_id, turn_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(streaming_content\) <= 4194304/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0032_turn_streaming_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /CREATE TABLE IF NOT EXISTS ai_agent_turn_detail/u);
  assert.match(upMigration, /WHERE turn\.streaming_content IS NOT NULL/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0032_turn_streaming_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_turn_detail/u);
});

test("session item payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_session_item_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "session item detail table must exist in the baseline");
  assert.match(block[0], /PRIMARY KEY \(tenant_id, organization_id, item_id\)/u);
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, item_id\)\s*REFERENCES ai_agent_session_item \(tenant_id, organization_id, item_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(content\) <= 262144/u);
  assert.match(block[0], /octet_length\(tool_arguments_json::text\) <= 262144/u);
  assert.match(block[0], /octet_length\(tool_result_json::text\) <= 1048576/u);
  assert.match(block[0], /octet_length\(provider_payload_json::text\) <= 1048576/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0033_session_item_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /CREATE TABLE IF NOT EXISTS ai_agent_session_item_detail/u);
  assert.match(upMigration, /FROM ai_agent_session_item AS item/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0033_session_item_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_session_item_detail/u);
});

test("turn input queue entry detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_turn_input_queue_entry_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "turn input queue entry detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, session_id, queue_entry_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, session_id, queue_entry_id\)\s*REFERENCES ai_agent_turn_input_queue_entry \([\s\S]*?\) ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(content\) <= 262144/u);
  assert.match(block[0], /octet_length\(attachment_names_json::text\) <= 65536/u);
  assert.match(block[0], /octet_length\(drive_refs_json::text\) <= 65536/u);
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0034_turn_input_queue_entry_detail.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_turn_input_queue_entry AS entry/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0034_turn_input_queue_entry_detail.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_turn_input_queue_entry_detail/u);
});

test("interaction payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_interaction_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "interaction detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, session_id, interaction_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, session_id, interaction_id\)\s*REFERENCES ai_agent_interaction \([\s\S]*?\) ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(prompt\) <= 262144/u);
  assert.match(block[0], /octet_length\(options_json::text\) <= 65536/u);
  assert.match(block[0], /octet_length\(request_json::text\) <= 65536/u);
  assert.match(block[0], /octet_length\(resolution_json::text\) <= 65536/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0035_interaction_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_interaction AS interaction/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0035_interaction_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_interaction_detail/u);
});

test("task payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_task_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "task detail table must exist in the baseline");
  assert.match(block[0], /PRIMARY KEY \(tenant_id, organization_id, task_id\)/u);
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, task_id\)\s*REFERENCES ai_agent_task \(tenant_id, organization_id, task_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(prompt\) <= 262144/u);
  assert.match(block[0], /octet_length\(metadata_json::text\) <= 65536/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0036_task_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_task AS task/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0036_task_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_task_detail/u);
});

test("webhook delivery payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_webhook_delivery_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "webhook delivery detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, webhook_id, delivery_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, webhook_id, delivery_id\)\s*REFERENCES ai_agent_webhook_delivery \([\s\S]*?\) ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(payload_json::text\) <= 2097152/u);
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0037_webhook_delivery_detail.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_webhook_delivery AS delivery/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0037_webhook_delivery_detail.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_webhook_delivery_detail/u);
});

test("agent version manifest detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_version_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "agent version detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, agent_id, version_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, agent_id, version_id\)\s*REFERENCES ai_agent_version \(tenant_id, organization_id, agent_id, version_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(manifest_json::text\) <= 1048576/u);
  assert.match(block[0], /octet_length\(default_code_task_intent_json::text\) <= 262144/u);
  const sqlSource = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/persistence/sql.rs",
    ),
    "utf8",
  );
  assert.match(
    sqlSource,
    /SQL_INSERT_AGENT_VERSION: &str =\s*"WITH inserted AS \(INSERT INTO ai_agent_version[\s\S]*?INSERT INTO ai_agent_version_detail/u,
  );
  assert.match(
    sqlSource,
    /WHERE inserted\.tenant_id = \$2 AND inserted\.organization_id = \$3/u,
  );
  assert.match(
    sqlSource,
    /SQL_SELECT_AGENT_VERSION: &str =\s*"SELECT [^"]*INNER JOIN ai_agent_version_detail AS detail/u,
  );
  assert.match(
    sqlSource,
    /SQL_LIST_AGENT_VERSIONS: &str =\s*"SELECT (?!.*_detail)/u,
  );
  const expertCatalog = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/expert_catalog.rs",
    ),
    "utf8",
  );
  assert.match(
    expertCatalog,
    /WITH inserted AS \([\s\S]*?INSERT INTO ai_agent_version_detail/u,
  );
  assert.match(
    expertCatalog,
    /INNER JOIN ai_agent_version_detail AS detail/u,
  );
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0041_agent_version_detail.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_version AS version/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0041_agent_version_detail.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_version_detail/u);
});

test("tool configuration default arguments detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_tool_configuration_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "tool configuration detail table must exist in the baseline");
  assert.match(block[0], /PRIMARY KEY \(tenant_id, organization_id, tool_id\)/u);
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, tool_id\)\s*REFERENCES ai_agent_tool_configuration \(tenant_id, organization_id, tool_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(default_arguments_json\) <= 262144/u);
  const sqlSource = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/persistence/sql.rs",
    ),
    "utf8",
  );
  assert.match(
    sqlSource,
    /SQL_UPSERT_AGENT_TOOL_CONFIGURATION: &str =\s*"WITH upserted AS \(INSERT INTO ai_agent_tool_configuration[\s\S]*?INSERT INTO ai_agent_tool_configuration_detail/u,
  );
  assert.match(
    sqlSource,
    /WHERE upserted\.tenant_id = \$3 AND upserted\.organization_id = \$4/u,
  );
  assert.match(
    sqlSource,
    /SQL_SELECT_AGENT_TOOL_CONFIGURATION: &str =\s*"SELECT [^"]*INNER JOIN ai_agent_tool_configuration_detail AS d/u,
  );
  assert.match(
    sqlSource,
    /SQL_LIST_AGENT_TOOL_CONFIGURATIONS: &str =\s*"SELECT (?!.*_detail)/u,
  );
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0040_tool_configuration_detail.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_tool_configuration AS configuration/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0040_tool_configuration_detail.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_tool_configuration_detail/u);
});

test("outbox claim reads payload and headers from the scoped detail row", () => {
  const sqlSource = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/persistence/sql.rs",
    ),
    "utf8",
  );
  const claim = sqlSource.match(
    /pub const SQL_CLAIM_PENDING_OUTBOX_EVENTS: &str =[\s\S]*?;\n/u,
  );
  assert.ok(claim, "outbox claim SQL must be defined");
  assert.match(
    claim[0],
    /FROM ai_agent_outbox_event_detail AS detail/u,
  );
  assert.match(claim[0], /detail\.payload_json::text AS payload_json/u);
  assert.match(claim[0], /detail\.headers_json::text AS headers_json/u);
  assert.match(
    claim[0],
    /detail\.tenant_id = event\.tenant_id AND detail\.organization_id = event\.organization_id AND detail\.event_id = event\.event_id/u,
  );
  assert.doesNotMatch(claim[0], /event\.payload_json/u);
  assert.doesNotMatch(claim[0], /event\.headers_json/u);
});

test("outbox event payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_outbox_event_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "outbox event detail table must exist in the baseline");
  assert.match(block[0], /PRIMARY KEY \(tenant_id, organization_id, event_id\)/u);
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, event_id\)\s*REFERENCES ai_agent_outbox_event \(tenant_id, organization_id, event_id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(payload_json::text\) <= 2097152/u);
  assert.match(block[0], /octet_length\(headers_json::text\) <= 65536/u);
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0038_outbox_event_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /FROM ai_agent_outbox_event AS event/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0038_outbox_event_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_outbox_event_detail/u);
});

test("audit event payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_audit_event_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "audit event detail table must exist in the baseline");
  assert.match(
    block[0],
    /PRIMARY KEY \(tenant_id, organization_id, audit_event_id\)/u,
  );
  assert.match(
    block[0],
    /FOREIGN KEY \(tenant_id, organization_id, audit_event_id\)\s*REFERENCES ai_agent_audit_event \(tenant_id, organization_id, id\)\s*ON DELETE CASCADE/u,
  );
  assert.match(block[0], /octet_length\(payload_json::text\) <= 65536/u);
  assert.match(
    baseline,
    /CONSTRAINT uk_ai_agent_audit_event_scope_id UNIQUE \(tenant_id, organization_id, id\)/u,
  );
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0039_audit_event_detail.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /CREATE UNIQUE INDEX IF NOT EXISTS uk_ai_agent_audit_event_scope_id/u);
  assert.match(upMigration, /FROM ai_agent_audit_event AS event/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0039_audit_event_detail.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP TABLE IF EXISTS ai_agent_audit_event_detail/u);
});

test("folded PostgreSQL baseline defines every table exactly once", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const createdTables = [
    ...baseline.matchAll(/CREATE TABLE IF NOT EXISTS\s+([a-z0-9_]+)\s*\(/giu),
  ].map((match) => match[1]);
  const duplicates = createdTables.filter(
    (tableName, index) => createdTables.indexOf(tableName) !== index,
  );
  assert.deepEqual(duplicates, [], "folded baseline must not repeat CREATE TABLE definitions");
});

test("pre-launch PostgreSQL up-migrations stay limited to the documented catch-up set", () => {
  const migrationRoot = path.join(repoRoot, "database/migrations/postgres");
  const upMigrations = readdirSync(migrationRoot).filter((fileName) =>
    fileName.endsWith(".up.sql"),
  );
  assert.deepEqual(
    upMigrations.sort(),
    [
      "0001_agent_tool_configuration_asset.up.sql",
      "0002_organization_id_not_null.up.sql",
      "0003_agent_execution_host_and_session_placement.up.sql",
      "0004_agent_allowed_role_codes.up.sql",
      "0005_agent_category.up.sql",
      "0006_agent_kind_runtime_and_category.up.sql",
      "0007_agent_runtime_family_from_implementation.up.sql",
      "0008_agent_kind_distribution_constraints.up.sql",
      "0009_builtin_chat_agent_tenant_visibility.up.sql",
      "0010_expert_catalog.up.sql",
      "0011_expert_market.up.sql",
      "0012_agent_category_taxonomy.up.sql",
      "0013_expert_team_coordinator_prompt.up.sql",
      "0014_agent_visibility_policy.up.sql",
      "0015_expert_collection_kind.up.sql",
      "0016_expert_team_allowed_role_codes.up.sql",
      "0017_expert_catalog_read_indexes.up.sql",
      "0018_expert_catalog_translation.up.sql",
      "0019_expert_catalog_read_model.up.sql",
      "0020_turn_department_snapshot.up.sql",
      "0021_expert_team_avatar_uri.up.sql",
      "0022_agent_visibility_policy_organization_scope.up.sql",
      "0023_expert_public_market_publication.up.sql",
      "0024_chat_payload_size_bounds.up.sql",
      "0025_hot_payload_and_policy_audit_bounds.up.sql",
      "0026_agent_audit_timestamp_completion.up.sql",
      "0027_model_configuration_profile_timestamptz.up.sql",
      "0028_chat_list_keyset_indexes.up.sql",
      "0029_runtime_execution_organization_scope.up.sql",
      "0030_agents_list_keyset_indexes.up.sql",
      "0031_runtime_execution_detail.up.sql",
      "0032_turn_streaming_detail.up.sql",
      "0033_session_item_detail.up.sql",
      "0034_turn_input_queue_entry_detail.up.sql",
      "0035_interaction_detail.up.sql",
      "0036_task_detail.up.sql",
      "0037_webhook_delivery_detail.up.sql",
      "0038_outbox_event_detail.up.sql",
      "0039_audit_event_detail.up.sql",
      "0040_tool_configuration_detail.up.sql",
      "0041_agent_version_detail.up.sql",
      "0042_model_configuration_profile_detail.up.sql",
      "0043_agents_reference_indexes.up.sql",
      "0044_core_manifest_payload_bounds.up.sql",
      "0045_expert_catalog_payload_bounds.up.sql",
      "0046_runtime_and_host_capabilities_bounds.up.sql",
      "0047_agent_growth.up.sql",
      "0048_agent_automation.up.sql",
    ],
    "pre-launch agents schema must not carry post-baseline migrations beyond the documented catch-up and catalog set; fold new schema into the baseline",
  );
});

test("chat payload bounds are enforced in baseline and the catch-up migration", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  for (const constraint of [
    "ck_ai_agent_session_item_content_size",
    "ck_ai_agent_session_item_provider_payload_size",
    "ck_ai_agent_turn_streaming_content_size",
    "ck_ai_agent_runtime_execution_input_payload_size",
    "ck_ai_agent_runtime_execution_output_payload_size",
  ]) {
    assert.match(
      baseline,
      new RegExp(`CONSTRAINT\\s+${constraint}\\s+CHECK`, "iu"),
      `baseline must define ${constraint}`,
    );
  }
  assert.match(
    baseline,
    /octet_length\(content\)\s*<=\s*262144/iu,
  );
  assert.match(
    baseline,
    /octet_length\(provider_payload_json::text\)\s*<=\s*1048576/iu,
  );
  assert.match(
    baseline,
    /octet_length\(streaming_content\)\s*<=\s*4194304/iu,
  );
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0024_chat_payload_size_bounds.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /NOT VALID/u);
  assert.match(upMigration, /VALIDATE CONSTRAINT/u);
  const downMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0024_chat_payload_size_bounds.down.sql"),
    "utf8",
  );
  assert.match(downMigration, /DROP CONSTRAINT IF EXISTS ck_ai_agent_turn_streaming_content_size/u);
});

test("model configuration profile payload detail row is scoped, bounded, cascaded, and backfilled", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const parent = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_model_configuration_profile \([\s\S]*?\n\);/u,
  );
  assert.ok(parent, "model configuration profile table must exist");
  assert.match(
    parent[0],
    /CONSTRAINT uk_ai_agent_model_configuration_profile_scope_id UNIQUE \(\s*tenant_id, organization_id, owner_user_id, profile_id\s*\)/u,
  );
  const detail = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_model_configuration_profile_detail \([\s\S]*?\n\);/u,
  );
  assert.ok(detail, "model configuration profile detail table must exist");
  assert.match(
    detail[0],
    /PRIMARY KEY \(tenant_id, organization_id, owner_user_id, profile_id\)/u,
  );
  assert.match(
    detail[0],
    /FOREIGN KEY \(tenant_id, organization_id, owner_user_id, profile_id\)\s*REFERENCES ai_agent_model_configuration_profile \(\s*tenant_id, organization_id, owner_user_id, profile_id\s*\)\s*ON DELETE CASCADE/u,
  );
  assert.match(detail[0], /octet_length\(configuration_json\) <= 1048576/u);
  assert.match(detail[0], /octet_length\(secret_bindings_json\) <= 262144/u);
  const storeSource = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/postgres_model_configuration_store.rs",
    ),
    "utf8",
  );
  assert.match(
    storeSource,
    /WITH upserted AS \(\s*INSERT INTO ai_agent_model_configuration_profile[\s\S]*?INSERT INTO ai_agent_model_configuration_profile_detail/u,
  );
  assert.match(
    storeSource,
    /WHERE upserted\.tenant_id = \$3\s*AND upserted\.organization_id = \$4\s*AND upserted\.owner_user_id = \$5/u,
  );
  assert.match(
    storeSource,
    /INNER JOIN ai_agent_model_configuration_profile_detail AS detail/u,
  );
  assert.match(
    storeSource,
    /SELECT profile_id, agent_id, configuration_version, status,\s*configuration_json, secret_bindings_json\s*FROM ai_agent_model_configuration_profile\s*WHERE agent_id = \$1/u,
    "profile list query must remain on the hot row during the compatibility window",
  );
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0042_model_configuration_profile_detail.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /ADD CONSTRAINT uk_ai_agent_model_configuration_profile_scope_id/u);
  assert.match(upMigration, /FROM ai_agent_model_configuration_profile AS profile/u);
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0042_model_configuration_profile_detail.down.sql",
    ),
    "utf8",
  );
  assert.match(
    downMigration,
    /DROP TABLE IF EXISTS ai_agent_model_configuration_profile_detail/u,
  );
  assert.match(
    downMigration,
    /DROP CONSTRAINT IF EXISTS uk_ai_agent_model_configuration_profile_scope_id/u,
  );
});

test("model configuration profile persists instants as TIMESTAMPTZ", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const block = baseline.match(
    /CREATE TABLE IF NOT EXISTS ai_agent_model_configuration_profile \([\s\S]*?\n\);/u,
  );
  assert.ok(block, "model configuration profile table must exist");
  assert.match(block[0], /\bcreated_at\s+TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP/u);
  assert.match(block[0], /\bupdated_at\s+TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP/u);
  assert.doesNotMatch(block[0], /\b(?:created_at|updated_at)\s+TEXT\b/u);
  const migration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0027_model_configuration_profile_timestamptz.up.sql"),
    "utf8",
  );
  assert.match(migration, /ALTER COLUMN created_at TYPE TIMESTAMPTZ/u);
  assert.match(migration, /ALTER COLUMN updated_at TYPE TIMESTAMPTZ/u);
});

test("tenant audit tables carry complete created_at and updated_at columns", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const tableBlock = (tableName) => {
    const match = baseline.match(
      new RegExp(`CREATE TABLE IF NOT EXISTS ${tableName} \\([\\s\\S]*?\\n\\);`, "u"),
    );
    assert.ok(match, `${tableName} must exist in the baseline`);
    return match[0];
  };
  for (const tableName of [
    "ai_agent_runtime_execution",
    "ai_agent_version",
    "ai_agent_webhook_delivery",
    "agent_visibility_policy",
  ]) {
    const block = tableBlock(tableName);
    assert.match(block, /\bcreated_at\s+TIMESTAMPTZ NOT NULL/u, `${tableName}.created_at`);
    assert.match(block, /\bupdated_at\s+TIMESTAMPTZ NOT NULL/u, `${tableName}.updated_at`);
  }
  const migration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0026_agent_audit_timestamp_completion.up.sql"),
    "utf8",
  );
  assert.match(migration, /COALESCE\(created_at, requested_at\)/u);
  assert.match(migration, /COALESCE\(updated_at, created_at\)/u);
  assert.match(migration, /COALESCE\(updated_at, completed_at, created_at\)/u);
});

test("remaining hot payload bounds and policy audit timestamp are enforced", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  for (const constraint of [
    "ck_ai_agent_outbox_event_payload_size",
    "ck_ai_agent_outbox_event_headers_size",
    "ck_ai_agent_webhook_delivery_payload_size",
    "ck_ai_agent_turn_input_queue_entry_attachments_size",
    "ck_ai_agent_turn_input_queue_entry_drive_refs_size",
    "ck_ai_agent_model_configuration_profile_configuration_size",
    "ck_ai_agent_model_configuration_profile_secret_bindings_size",
    "ck_ai_agent_manifest_json_size",
    "ck_ai_agent_default_intent_json_size",
    "ck_ai_agent_version_manifest_size",
    "ck_ai_agent_version_default_intent_size",
    "ck_ai_agent_webhook_subscription_event_types_size",
    "ck_ai_agent_tool_configuration_default_arguments_size",
    "ck_ai_agent_tags_json_size",
    "ck_ai_agent_allowed_role_codes_size",
    "ck_ai_agent_category_tags_json_size",
    "ck_ai_agent_category_attributes_json_size",
    "ck_ai_expert_team_tags_json_size",
    "ck_ai_expert_team_tags_en_json_size",
    "ck_ai_expert_team_examples_json_size",
    "ck_ai_expert_team_examples_en_json_size",
    "ck_ai_expert_team_member_instructions_size",
    "ck_ai_expert_persona_text_size",
    "ck_ai_agent_runtime_binding_capabilities_size",
    "ck_ai_agent_execution_host_capabilities_bytes",
  ]) {
    assert.match(
      baseline,
      new RegExp(`CONSTRAINT\\s+${constraint}\\s+CHECK`, "iu"),
      `baseline must define ${constraint}`,
    );
  }
  assert.match(
    baseline,
    /CREATE TABLE IF NOT EXISTS agent_visibility_policy \([\s\S]*?created_at\s+TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP/iu,
  );
  const upMigration = readFileSync(
    path.join(repoRoot, "database/migrations/postgres/0025_hot_payload_and_policy_audit_bounds.up.sql"),
    "utf8",
  );
  assert.match(upMigration, /ADD COLUMN IF NOT EXISTS created_at TIMESTAMPTZ NOT NULL DEFAULT CURRENT_TIMESTAMP/u);
  assert.match(upMigration, /NOT VALID/u);
  assert.match(upMigration, /VALIDATE CONSTRAINT/u);
});

test("core manifest payload bounds attach and validate online in migration 0044", () => {
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0044_core_manifest_payload_bounds.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /ADD CONSTRAINT %I CHECK \(%s\) NOT VALID/u);
  assert.match(upMigration, /VALIDATE CONSTRAINT %I/u);
  for (const constraint of [
    "ck_ai_agent_manifest_json_size",
    "ck_ai_agent_default_intent_json_size",
    "ck_ai_agent_version_manifest_size",
    "ck_ai_agent_version_default_intent_size",
    "ck_ai_agent_webhook_subscription_event_types_size",
    "ck_ai_agent_tool_configuration_default_arguments_size",
  ]) {
    assert.ok(
      upMigration.includes(constraint),
      `migration 0044 must attach and validate ${constraint}`,
    );
  }
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0044_core_manifest_payload_bounds.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP CONSTRAINT IF EXISTS ck_ai_agent_manifest_json_size/u);
});

test("expert catalog payload bounds attach and validate online in migration 0045", () => {
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0045_expert_catalog_payload_bounds.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /ADD CONSTRAINT %I CHECK \(%s\) NOT VALID/u);
  assert.match(upMigration, /VALIDATE CONSTRAINT %I/u);
  for (const constraint of [
    "ck_ai_agent_tags_json_size",
    "ck_ai_agent_allowed_role_codes_size",
    "ck_ai_agent_category_tags_json_size",
    "ck_ai_agent_category_attributes_json_size",
    "ck_ai_expert_team_tags_json_size",
    "ck_ai_expert_team_tags_en_json_size",
    "ck_ai_expert_team_examples_json_size",
    "ck_ai_expert_team_examples_en_json_size",
    "ck_ai_expert_team_member_instructions_size",
    "ck_ai_expert_persona_text_size",
  ]) {
    assert.ok(
      upMigration.includes(constraint),
      `migration 0045 must attach and validate ${constraint}`,
    );
  }
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0045_expert_catalog_payload_bounds.down.sql",
    ),
    "utf8",
  );
  assert.match(downMigration, /DROP CONSTRAINT IF EXISTS ck_ai_expert_persona_text_size/u);
});

test("runtime and host capabilities bounds attach and validate online in migration 0046", () => {
  const upMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0046_runtime_and_host_capabilities_bounds.up.sql",
    ),
    "utf8",
  );
  assert.match(upMigration, /ADD CONSTRAINT %I CHECK \(%s\) NOT VALID/u);
  assert.match(upMigration, /VALIDATE CONSTRAINT %I/u);
  assert.ok(upMigration.includes("ck_ai_agent_runtime_binding_capabilities_size"));
  assert.ok(upMigration.includes("ck_ai_agent_execution_host_capabilities_bytes"));
  const downMigration = readFileSync(
    path.join(
      repoRoot,
      "database/migrations/postgres/0046_runtime_and_host_capabilities_bounds.down.sql",
    ),
    "utf8",
  );
  assert.match(
    downMigration,
    /DROP CONSTRAINT IF EXISTS ck_ai_agent_runtime_binding_capabilities_size/u,
  );
  assert.match(
    downMigration,
    /DROP CONSTRAINT IF EXISTS ck_ai_agent_execution_host_capabilities_bytes/u,
  );
});

test("baseline outbox dedupe is tenant and organization scoped", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  assert.match(
    baseline,
    /CONSTRAINT\s+uk_ai_agent_outbox_event_dedupe\s+UNIQUE\s*\(\s*tenant_id,\s*organization_id,\s*dedupe_key\s*\)/iu,
  );
});

test("provider session identity stays normalized and unique for its full lifecycle", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const tableSql = extractCreateTableSql(
    baseline,
    "ai_agent_session_runtime_binding",
  );

  assert.match(
    tableSql,
    /provider_session_id\s+IS\s+NULL\s+OR\s*\(\s*provider_session_id\s+<>\s+''\s+AND\s+provider_session_id\s*=\s*BTRIM\(provider_session_id\)/iu,
  );
  assert.match(
    baseline,
    /CREATE\s+UNIQUE\s+INDEX\s+IF\s+NOT\s+EXISTS\s+uk_ai_agent_session_runtime_binding_provider_session[\s\S]*?\(\s*tenant_id,\s*organization_id,\s*owner_user_id,\s*provider_binding_id,\s*provider_id,\s*provider_session_id\s*\)\s+WHERE\s+provider_session_id\s+IS\s+NOT\s+NULL\s*;/iu,
  );
  assert.doesNotMatch(
    baseline,
    /uk_ai_agent_session_runtime_binding_provider_session[\s\S]*?status\s*<>\s*3/iu,
  );
});

test("resource user-state baseline uses the canonical last-read item sequence", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const tableSql = extractCreateTableSql(
    baseline,
    "ai_agent_resource_user_state",
  );

  assert.match(tableSql, /last_read_item_sequence\s+BIGINT/iu);
  assert.doesNotMatch(tableSql, /last_seen_item_sequence/iu);
});

test("audit baseline accepts every action emitted by the runtime", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  const domain = readFileSync(
    path.join(
      repoRoot,
      "crates/sdkwork-intelligence-agents-service/src/domain.rs",
    ),
    "utf8",
  );
  const actionCodes = Array.from(
    domain
      .match(/pub fn action_code[\s\S]*?\r?\n    \}\r?\n\}/u)?.[0]
      ?.matchAll(/=>\s*"([a-z_]+)"/gu) ?? [],
    (match) => match[1],
  );

  assert.ok(actionCodes.length > 0, "runtime audit action codes must be discoverable");
  for (const actionCode of actionCodes) {
    assert.match(
      baseline,
      new RegExp(`'${actionCode}'`, "u"),
      `audit constraint must accept runtime action ${actionCode}`,
    );
  }
});

test("audit baseline supports non-agent aggregates without fabricated agent keys", () => {
  const baseline = readFileSync(
    path.join(repoRoot, "database/ddl/baseline/postgres/0001_agents_baseline.sql"),
    "utf8",
  );
  assert.match(baseline, /aggregate_type\s+VARCHAR\(64\)\s+NOT NULL/iu);
  assert.match(baseline, /agent_internal_id\s+BIGINT,/iu);
  assert.match(baseline, /agent_id\s+VARCHAR\(128\),/iu);
  assert.match(baseline, /aggregate_type\s+<>\s+'agent'/iu);
});

function extractCreateTableSql(baseline, tableName) {
  const start = baseline.indexOf(`CREATE TABLE IF NOT EXISTS ${tableName} (`);
  assert.notEqual(start, -1, `${tableName} must exist in the PostgreSQL baseline`);
  const end = baseline.indexOf("\n);", start);
  assert.notEqual(end, -1, `${tableName} DDL must have a closing delimiter`);
  return baseline.slice(start, end + 3);
}

function extractConstraintSql(tableSql, constraintName) {
  const start = tableSql.indexOf(`CONSTRAINT ${constraintName} CHECK (`);
  assert.notEqual(start, -1, `${constraintName} must exist`);
  const nextConstraint = tableSql.indexOf("\n    CONSTRAINT ", start + 1);
  return tableSql.slice(start, nextConstraint === -1 ? tableSql.length : nextConstraint);
}

function extractSingleColumnCheckValues(tableSql, constraintName) {
  return Array.from(
    extractConstraintSql(tableSql, constraintName).matchAll(/'([^']+)'/gu),
    (match) => match[1],
  );
}

function extractPairCheckValues(tableSql, constraintName) {
  return Array.from(
    extractConstraintSql(tableSql, constraintName).matchAll(
      /\('([^']+)',\s*'([^']+)'\)/gu,
    ),
    (match) => `${match[1]}/${match[2]}`,
  );
}

const databaseContractDocumentationFiles = [
  "database/README.md",
  "database/SCHEMA_DESIGN.md",
  "database/MIGRATION_SUMMARY.md",
];

const forbiddenDatabaseContractPhrases = [
  /\bpost-GA\b/iu,
  /\bunimplemented\b/iu,
  /\bdeferred until\b/iu,
  /\buntil\b[\s\S]{0,80}\bimplemented\b/iu,
  /\bTBD\b/iu,
];

test("database contract docs describe current scope without deferred debt wording", () => {
  for (const relativePath of databaseContractDocumentationFiles) {
    const content = readFileSync(path.join(repoRoot, relativePath), "utf8");

    for (const pattern of forbiddenDatabaseContractPhrases) {
      assert.doesNotMatch(
        content,
        pattern,
        `${relativePath} must describe current database scope and entry criteria instead of deferred or unimplemented work`,
      );
    }
  }
});
