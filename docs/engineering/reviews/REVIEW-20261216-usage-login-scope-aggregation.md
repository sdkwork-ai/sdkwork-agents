# REVIEW-20261216: AI 用量统计按登录作用域聚合

- Status: implemented（本地验证通过）
- Date: `2026-12-16`
- Owner: `agents-platform`
- Scope: `sdkwork-agents` 的 usage 读模型与 `/backend/v3/api/ai/usage/*`、`/app/v3/api/ai/usage/*`

## 背景

`/analytics` 的用量汇总来自 `GET /backend/v3/api/ai/usage/summary`。原实现中 SQL 与内存仓库都无条件绑定
`organization_id = 调用方解析出的 scope`。`TENANT` 登录解析出的组织 scope 是 `0`，所以租户管理员只能看到
`organization_id = 0` 的哨兵行，真实业务组织里产生的 turn 用量全部读不到（汇总为 0、记录为空）。

产品明确要求：

- `TENANT` 登录（组织 scope `0`）统计该租户内**所有组织**的用量数据；
- `ORGANIZATION` 登录（正数组织 scope）只统计**本组织**的用量数据；
- 两种 scope 都必须先绑定已验证的 `tenant_id`，不得跨租户。

## 实现

- 作用域判定：`scope == 0 ⇒ 租户内全部组织行；scope 为正数 ⇒ 仅该 organization_id`。`tenant_id` 始终作为必选谓词。
- Postgres SQL：`SQL_SUMMARIZE_AGENT_USAGE`、三个 `SQL_SUMMARIZE_AGENT_USAGE_GROUPS_BY_*`、
  `SQL_LIST_AGENT_USAGE_RECORDS` 使用 `($2::bigint = 0 OR organization_id = $2)`。
- 内存仓库：`usage_turn_matches` 通过 `usage_scope_matches` 应用同一语义；summary、分组、records 与 export
  共用该谓词。
- 会话数口径：`ai_agent_session` 的唯一键是 `(tenant_id, organization_id, session_id)`，所以租户级汇总的
  `sessionCount` 按 `(organization_id, session_id)` 去重（SQL `COUNT(DISTINCT (organization_id, session_id))`，
  内存 `BTreeSet<(u64, String)>`）。否则同一 session id 出现在两个组织时会被少算。
- 同一解析作用域同时进入 records、export、分组统计与游标 scope fingerprint，保证各 usage 读面看到同一批数据。
- 写路径、会话/任务/组织目录等其它按组织绑定的接口未改变。
- OpenAPI 的 summary / records / exports 描述同步说明了两种登录 scope 的读模型；通过
  `node sdks/workspace-agent-sdkgen.mjs --mode apply` 重新生成 SDK 产物。

## 验证

- `cargo test -p sdkwork-intelligence-agents-service --lib usage`：17 passed（含新增
  `infrastructure::tests::usage_read_scope_aggregates_whole_tenant_and_isolates_organizations` 与
  `persistence::sql::tests::usage_read_models_bind_tenant_wide_or_single_organization_scope`）。
- `cargo test -p sdkwork-intelligence-agents-service --lib --features postgres-sync usage_read_models`：1 passed。
- `node ../sdkwork-specs/tools/check-api-operation-patterns.mjs --workspace .`：passed。
- `node ../sdkwork-specs/tools/check-tenant-isolation-sql.mjs --root .`：仍报告 2 条既有 DB091
  （`sql.rs` 的 `SQL_LIST_AGENT` / `SQL_COUNT_AGENT`，本次未改动）；本次修改的 usage SQL 未产生新违规。

## 已知边界

- `/analytics` 的 summary 总量由服务端聚合，租户/组织 scope 均准确；每日趋势与智能体/模型排行仍基于
  有界的 usage records 窗口（最多 5×100 条）由控制台聚合，超出时页面显式提示 truncated。模型排行与
  每日趋势若要完全服务端化，需要为 summary 增加按模型/日期分组的契约能力。
- 生产组合根尚未接入 IAM-backed `TurnDepartmentResolver`（既有缺口），所以 `group_by=department`
  在真实部署里仍可能全部落入 `unattributed`；组织登录下的部门明细继续由控制台使用 IAM 目录组合。

## 2026-12-17 规范登记

该读模型已登记为 `sdkwork-specs/API_SPEC.md` §10.4.1 的「Declared Cross-Scope Analytics Read
Models」：只有该表列出的只读操作（本模块的 `agents.usage.summary.retrieve`、
`agents.usage.records.list`、`agents.usage.exports.create`）可以在 `TENANT` 登录下聚合已验证租户内
全部组织的数据，`ORGANIZATION` 登录始终只绑定本组织，`tenant_id` 谓词始终必填。其它读写操作不受此
特例影响，仍遵循 `TENANT` 绑定 `organization_id = 0` 的通用规则。
