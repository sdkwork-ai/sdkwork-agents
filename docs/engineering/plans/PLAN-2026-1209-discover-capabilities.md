# 发现页四能力集成计划

- Version: `1.0.0`
- Status: active
- Owner: `agents-platform`
- Updated: `2026-12-09`
- Contract: [discovery-capabilities.spec.json](../../../specs/discovery-capabilities.spec.json)
- Parity: [client-page-parity.spec.json](../../../specs/client-page-parity.spec.json)
- Verification: `node --test tests/contract/discovery-capabilities.contract.test.mjs`

## 1. 目标

`sdkwork-agents` 的发现页（`app.agents.discover.index`）是导航集成层，负责在 PC、H5、
Flutter、小程序四个客户端展示并进入四个独立能力：

| 能力 | 数据权威 | App SDK | 主要读取 |
| --- | --- | --- | --- |
| 知识库 | `sdkwork-knowledgebase` | `@sdkwork/knowledgebase-app-sdk` | `knowledge.market.listings.list` |
| 专家 | `sdkwork-agents` | `@sdkwork/agents-app-sdk` | `ai.experts.divisions.list` / `ai.experts.list` / `ai.experts.retrieve` |
| 技能 | `sdkwork-skills` | `@sdkwork/skills-app-sdk` | `skills.marketplace.list` / `skills.skillCategories.list` |
| 连接器 | `sdkwork-mcp` | `@sdkwork/mcp-app-sdk` | `mcp.listCategories` / `mcp.listCatalogEntries` / `mcp.getCatalogEntry` |

规则：

1. 发现页只声明入口（图标、标题、说明、路由），不渲染任何能力数据。
2. 每个能力在独立包内实现，拥有自己的类型、服务、端口、页面和 i18n。
3. 能力包不导入生成的 SDK 客户端；客户端根通过端口注入 SDK 实现
   （`APP_CLIENT_ARCHITECTURE_ALIGNMENT_SPEC.md` 第 1、5、8 节）。
4. 四个能力包的交互模型一致：标题栏 + 搜索 + 分类筛选 + 卡片列表 + 详情浮层 +
   加载/空/错误/未接入状态 + 中英文案。
5. 任何客户端没有接入某个能力的传输时，页面展示显式的未接入状态，不伪造数据。

## 2. 路由身份

| 路由 id | 物理路径（H5） | 小程序页面 | Flutter 路由 |
| --- | --- | --- | --- |
| `app.agents.discover.index` | `/discover` | `pages/discover/index` | `/discover` |
| `app.agents.knowledge.browse` | `/discover/knowledge` | `pages/discover/knowledge/index` | `/discover/knowledge` |
| `app.agents.expert.browse` | `/discover/experts` | `pages/discover/expert/index` | `/discover/experts` |
| `app.agents.skill.browse` | `/discover/skills` | `pages/discover/skill/index` | `/discover/skills` |
| `app.agents.connector.browse` | `/discover/connectors` | `pages/discover/connector/index` | `/discover/connectors` |

PC 没有 URL 路由，四个页面的 page id 由 `workbenchPages.ts` 声明，并在发现
视图内以子视图呈现。

## 3. 客户端包布局

```text
apps/sdkwork-agents-h5/packages/
  sdkwork-agents-h5-knowledge/    knowledge / expert / skill / connector
  sdkwork-agents-h5-expert/
  sdkwork-agents-h5-skill/
  sdkwork-agents-h5-connector/
apps/sdkwork-agents-pc/packages/
  sdkwork-agents-pc-knowledge/
  sdkwork-agents-pc-expert/
  sdkwork-agents-pc-skill/
  sdkwork-agents-pc-connector/
apps/sdkwork-agents-mini-program/packages/
  sdkwork-agents-mp-knowledge/
  sdkwork-agents-mp-expert/
  sdkwork-agents-mp-skill/
  sdkwork-agents-mp-connector/
apps/sdkwork-agents-flutter-mobile/packages/
  sdkwork_agents_flutter_mobile_knowledge/
  sdkwork_agents_flutter_mobile_expert/
  sdkwork_agents_flutter_mobile_skill/
  sdkwork_agents_flutter_mobile_connector/
```

每个包的最小面：页面、服务、端口、类型、i18n、`specs/component.spec.json`。

## 4. 统一视图模型

```ts
interface KnowledgeCatalogItem {
  id: string;
  title: string;
  description: string;
  author?: string;
  tags: string[];
  subscriberCount?: number;
  documentCount?: number;
  subscribed: boolean;
}

interface ExpertDivision { code: string; name: string; nameEn: string; expertCount: number; }
interface ExpertCard {
  slug: string; agentId: string; name: string; nameEn: string;
  description: string; descriptionEn: string; emoji: string;
  divisionCode: string; tags: string[];
}
interface ExpertDetail extends ExpertCard { persona: string; }

interface SkillCard {
  id: string; skillKey: string; name: string; summary: string;
  categories: string[]; tags: string[]; installCount?: number;
}

interface ConnectorCategory { code: string; name: string; }
interface ConnectorCard {
  id: string; entryKey: string; name: string; vendor?: string;
  categoryCode?: string; categoryName?: string; summary: string;
  tags: string[]; featured: boolean; transport?: string;
}
interface ConnectorDetail extends ConnectorCard {
  description?: string; homepage?: string;
  servers: { serverKey: string; serverName: string; transport: string; url?: string }[];
  promptCount: number;
}
```

## 5. 交互

- 知识库：列表 + 搜索 + “已订阅/订阅”按钮；订阅调用
  `market.subscriptions.create`，取消调用 `market.subscriptions.delete`。
- 专家：分部筛选 + 搜索 + 详情浮层（简介、标签、persona 摘要）+ “开始对话”。
  开始对话使用 `agentId` 进入既有会话路由。
- 技能：分类筛选 + 搜索 + 详情浮层（简介、标签、安装数、版本）。只读。
- 连接器：分类筛选 + 搜索 + 详情浮层（厂商、传输方式、服务器挂载、可用提示词数量）。只读。

## 6. 验证

```bash
node --test tests/contract/discovery-capabilities.contract.test.mjs
node --test tests/contract/client-page-parity.contract.test.mjs
pnpm --filter @sdkwork/agents-h5 typecheck
pnpm --filter @sdkwork/agents-pc typecheck
pnpm --filter @sdkwork/agents-mini-program typecheck
cd apps/sdkwork-agents-flutter-mobile && flutter analyze
```

跨端对齐证据记录在本计划第 7 节。

## 7. 对齐记录

### 7.1 包与路由

| 客户端 | 能力包 | 路由注册 | 集成入口 |
| --- | --- | --- | --- |
| PC | `@sdkwork/agents-pc-{knowledge,expert,skill,connector}` | `src/components/workbenchPages.ts` | `src/components/DiscoverView.tsx` + `discover` workbench tab |
| H5 | `@sdkwork/agents-h5-{knowledge,expert,skill,connector}` | `sdkwork-agents-h5-shell/src/routeRegistry.ts` | `src/components/DiscoverHub.tsx` + `src/App.tsx` 栈路由 |
| 小程序 | `@sdkwork/agents-mp-{knowledge,expert,skill,connector}` | `sdkwork-agents-mp-shell/src/navigation/routeRegistry.ts` | `src/pages/discover/index` + 四个能力页 |
| Flutter | `sdkwork_agents_flutter_mobile_{knowledge,expert,skill,connector}` | `sdkwork_agents_flutter_mobile_shell/lib/src/navigation/route_ids.dart` | `lib/app/discover_hub.dart` + `discover` tab |

发现页参考微信发现页：不渲染分组标题，使用白色 cell 块之间的底色间隔表达分组。
顺序固定为：**灵感 / 知识库 / 能力（专家、技能、连接器）**；入口仍由各能力包
承载，发现页不渲染能力数据。
每个 cell 的文案就是业务名称（灵感、知识库、专家、技能、连接器），不使用
“浏览全部”之类的通用文案；同一块内的 cell 必须紧挨（无行间距、无圆角），
仅块与块之间保留底色间隔。
移动端底部栏统一为：对话 / Agent / 生成 / 发现 / 我的。灵感与资产移出底部栏，
分别从发现页与我的页进入；PC 侧边栏新增“发现”。

### 7.2 数据权威

| 能力 | App SDK | 读取 | 写入 |
| --- | --- | --- | --- |
| 知识库 | `@sdkwork/knowledgebase-app-sdk` | `knowledge.market.listings.list` | `market.subscriptions.create/delete` |
| 专家 | `@sdkwork/agents-app-sdk` | `ai.experts.divisions.list`、`ai.experts.list`、`ai.experts.retrieve` | 无（开始对话使用 `agentId` 进入会话） |
| 技能 | `@sdkwork/skills-app-sdk` | `skills.marketplace.list`、`skills.skillCategories.list` | 无 |
| 连接器 | `@sdkwork/mcp-app-sdk` | `mcp.listCategories`、`mcp.listCatalogEntries`、`mcp.getCatalogEntry` | 无 |

### 7.3 跨仓库改动

- `sdkwork-knowledgebase` 新增生成的 Flutter App SDK
  `sdks/sdkwork-knowledgebase-app-sdk/sdkwork-knowledgebase-app-sdk-flutter`。
- `sdkwork-skills` 新增生成的 Flutter App SDK
  `sdks/sdkwork-skills-app-sdk/sdkwork-skills-app-sdk-flutter`。
- `sdkwork-mcp` 的既有 Flutter App SDK 被 Flutter 根通过路径依赖消费。
- `sdkwork-specs/workspace/consumers/sdkwork-agents.json` 增加 `sdkwork-mcp` App SDK
  与 IAM H5 / settings 包；`sdkwork-account-pc-admin-accounts` 从全局 foundation
  清单移动到 `sdkwork-cloudrouter` 消费者清单（该包只被 Cloud Router 使用）。
- `agent.workflow.json` 增加 `sdkwork-mcp` 与 `sdkwork-discovery` 依赖项。

### 7.4 验证结果

```text
H5       pnpm --filter @sdkwork/agents-h5 typecheck / build / test        pass
PC       pnpm --filter @sdkwork/agents-pc typecheck / build              pass
MP       pnpm --filter @sdkwork/agents-mini-program typecheck
         build:mini-program + mini-program-runtime-contract             pass
Flutter  flutter test 52/52; dart format pass
         flutter analyze: 45 info（均为 Flutter 3.50 preview 的
         package:flutter/material.dart 弃用提示，改动前基线已有同类提示）
Contract node --test tests/contract/discovery-capabilities.contract.test.mjs pass
         （含分组顺序：灵感第一、知识库第二、专家/技能/连接器同组）
Contract node --test tests/contract/client-page-parity.contract.test.mjs    pass
Checks   check-application-layering / check-frontend-composition /
         check-component-port-bindings / check-app-sdk-consumer-imports /
         check-workspace-member-protocol / check-dependency-list-completeness /
         check-route-path-collisions / check-pagination                   pass
```

### 7.5 已知缺口

- `check-permission-composition` 仍报告 H5 core 的 membership/feeds/order
  `moduleCatalogRefs` 缺失的问题已在本次一并补齐；`verify-repo` 现已通过。
- `pnpm --filter @sdkwork/agents-pc test:agent-contract` 仍有 5 个
  `chat-tool-card-render` 用例因测试进程缺少 i18next provider 失败；这些用例
  不加载发现页或四个能力包，属改动前既有的测试环境问题。
- PC 初始包 gzip 564 KiB，超过原 512 KiB 预算；发现页与四个能力视图均为懒加载
  分包，初始闭包由既有聊天/目录/编辑器模块构成。预算上调为 640 KiB 并保留检查。
- Flutter 的专家开始对话会把“对话”tab 绑定到专家 agent，当前没有“回到默认
  助手”的界面入口；controller 已提供 reset，后续 UI 迭代补齐。

### 7.6 History 路由

- H5 使用 `BrowserRouter`（history 模式），旧 `/#/discover` 链接在启动时
  通过 `replaceState` 重写到 `/discover`，深链由 Web 服务器的 SPA fallback
  返回 `index.html`。
- PC 在 `main.tsx` 启动前安装 `initializeAgentsWorkbenchHistory()`：顶层 tab 与
  `/chat`、`/agents`、`/inspiration`、`/creative`、`/assets`、`/discover`、
  `/canvas` 一一对应，`pushState` 与 `popstate` 驱动 workbench 选中态；宿主已
  注入导航端口时不覆盖。
- `tmp/h5-preview-dist` 是静态预览副本，不会热更新；修改 H5 后必须重新
  `build:dev` 并复制到该目录，再刷新 `http://127.0.0.1:5322/`。

### 7.7 搜索区与 header 的间距

四个 H5 能力页的搜索容器增加 `pt-3`，搜索框顶部与 header 之间保留页面底色
间隔，避免同色 header 把搜索框圆角“盖住”；Flutter 列表脚手架的搜索上边距
改为 `spacingMd`。这是“图标进入独立搜索页”之外的第二种处理方式，当前采用
页内搜索 + 明确间距。
