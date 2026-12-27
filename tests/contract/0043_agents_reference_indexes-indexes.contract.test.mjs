#!/usr/bin/env node
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const baseline = readFileSync(path.join(ROOT, 'database/ddl/baseline/postgres/0001_agents_baseline.sql'), 'utf8');
const up = readFileSync(path.join(ROOT, 'database/migrations/postgres/0043_agents_reference_indexes.up.sql'), 'utf8');
const down = readFileSync(path.join(ROOT, 'database/migrations/postgres/0043_agents_reference_indexes.down.sql'), 'utf8');
const expected = ["idx_ai_agent_audit_event_tenant_id_agent_internal_id","idx_ai_agent_project_tenant_id_default_agent_id","idx_ai_agent_session_tenant_id_agent_id","idx_ai_agent_session_tenant_id_organization_id_parent__ff56c93e","idx_ai_agent_session_runtime_binding_tenant_id_organiz_08045811","idx_ai_agent_turn_tenant_id_agent_id","idx_ai_agent_turn_tenant_id_organization_id_session_id_e6be1bf4","idx_ai_agent_turn_input_queue_entry_tenant_id_agent_id","idx_ai_agent_session_item_tenant_id_organization_id_se_16550cad","idx_ai_agent_interaction_tenant_id_organization_id_ses_c62bb2c0","idx_ai_agent_session_checkpoint_tenant_id_organization_0bfcd653","idx_ai_agent_task_tenant_id_agent_id","idx_ai_agent_task_tenant_id_organization_id_session_id_f8b4cbd7","idx_ai_agent_task_run_tenant_id_organization_id_sessio_de925496","idx_ai_agent_task_run_tenant_id_organization_id_retry_of_run_id","idx_ai_expert_translation_tenant_id_expert_agent_id"];
for (const name of expected) {
  assert.ok(name.length <= 63, `index name too long: ${name}`);
  assert.ok(baseline.includes(`CREATE INDEX IF NOT EXISTS ${name}`), `baseline missing ${name}`);
  assert.ok(up.includes(`CREATE INDEX CONCURRENTLY IF NOT EXISTS ${name}`), `up missing ${name}`);
  assert.ok(down.includes(`DROP INDEX CONCURRENTLY IF EXISTS ${name}`), `down missing ${name}`);
}
process.stdout.write('0043_agents_reference_indexes-indexes.contract.test.mjs passed (' + expected.length + ' indexes)\n');
