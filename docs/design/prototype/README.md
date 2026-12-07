# Prototype of the product

A clickable prototype of [the product design](../product.md). Open `index.html` in a browser. There is no server and nothing to install.

Everything in it is made up: the people, the grants, the tables and their profiles, the metrics, and the few rows the numbers are computed from in the page. Nothing is sent anywhere, and what is changed is forgotten on reload. Its words are Chinese; the design document is in English with a Chinese translation.

There is no model behind it either. What the assistant says is written beforehand in `data.js` or put together from the assets, and its panel says so.

It is for deciding how pages read and flow. It is not the start of the front end's code. Its frame follows a data platform's workspace: a sidebar, a search, a catalog with a page for each object, and an assistant docked beside the work.

## A tour

The switch at the top right signs in as another person, or as an agent outside the product. Adding `?user=<id>` to the address starts as that actor: `lin`, `zhoulan`, `shentuo`, `guheng`, `bailu`, `qinyue`, `weichuan`, `agent`.

### From a table to a release

| Sign in as | Try | Shows |
| --- | --- | --- |
| 沈拓, data engineer | 目录: the tree, a table under 数据源 | Structure and profile and no row of data; what the profile suggests; a sensitive column |
| 沈拓 | On the table `payment_events`: 创建 ▾ → 数据集，由助手起草 | The editor opens with the assistant beside it: the tools it called, then five changes as differences, each to 采纳 or 拒绝, and what it leaves for a person to decide |
| 沈拓 | In the editor: tick another grain; 生成说明 on the fields; switch 界面 / `<>` 文本 | Problems at the foot as you edit; descriptions suggested in place; the form and the text as two views; the cube it will generate |
| 沈拓 | An analysis view (目录 → 分析视图 → 编辑): take and leave paths and members | The members the view offers, the dimensions it cannot reach and what follows, the Cube view it will generate |
| 沈拓 | An object's page: 概览, 定义, 血缘, 质量, 生成的模型, 历史; on 概览 a missing description → 生成 | One page for every object with the same tabs; a description to accept, edit or dismiss |
| 沈拓 | ＋新建 → 技术指标; add a filter on the input; in the assistant `/修复`, `/对账` | Differences from the primary computed as it is configured; a repair proposed where there are grounds, declined where the words are the author's; a reconciliation by month |
| 周岚, business owner | 首页: 交给助手起草 → 开始 | A whole change drafted: nine tools, then a change unit in draft |
| 周岚 | That change unit: 谁写的 → 确认把握高的, then 确认 the one left; answer the question; 校验; 提交评审 | What the assistant was sure of is confirmed together, the rest one by one; it cannot be submitted while something is unconfirmed or a question is unanswered |
| 周岚 | 目录 → 业务指标 → 导入文本; in an editor `<>` 文本: change a line, add a key the contract does not have | A text becomes a draft; the text is edited and the form follows; an unknown key is a problem |
| 周岚 | A change unit: 导出为文件; 助手 → 说明 | A change unit as its asset files; the model is the deployer's, and no row of data goes to it |
| 顾衡, release approver | The change unit: 差异, 谁写的, 影响, 数据检查 → 批准 | A review that starts from how the change was written |
| 顾衡 | 发布: the admission checks → 发布为新版本 → 使生效; a version's record; 回滚 | A release is not in effect until it is put into effect; its record says who approved each change unit |

### Asking, and access

| Sign in as | Try | Shows |
| --- | --- | --- |
| 林珂, analyst | 指标 → 已付赔款 → 探索, group by 区域, 运行 | A structured query, not a sentence. A row-level scope: only 华东 comes back, the filter offers only 华东 |
| 林珂 | 依据 on the result; 查询历史 | Every number has a number of its own, and its basis can be opened later |
| 林珂 | A metric under 未授予: 申请访问; search 疑似欺诈 | Its name and definition and nothing of its data; a restricted metric is not listed and not found |
| 白露, domain owner | 访问: 申请, 授予 (a dialog), 以他人身份查看, 审计; a metric's 权限 tab | Grants by metric and by rows; a request answered; seeing exactly what another sees, under a bar, with an audit entry |
| 白露, then 秦越 | 授予 to 理赔业务, 白露's own group; as 秦越, 批准 | A grant to one's own group is not in effect until a second domain owner approves it |
| 林珂, after the new version is in effect | Explore 已付赔款 with 实时 | The realtime implementation's view has no field for region, so it cannot be held to her scope: refused, and no unscoped number is shown |
| 顾衡, after the new version is in effect | Explore 已付赔款 with 实时, from 2026-01, 车险 and 财产险 | The second implementation answers, and the page says why before it runs |

### Agents, operation

| Sign in as | Try | Shows |
| --- | --- | --- |
| 外部智能体 (`?user=agent`) | 目录, 变更 | An actor with a list of tools: it drafts, validates and proposes; nothing approves, 发布 and 访问 are not there, and it has no assistant |
| 魏川, operator | 服务, 执行, 助手运行, 发现 | How calls ended, and no number of any metric; what the assistant was handed and left |
| 沈拓 | 发现 → 让助手起草修改 | A finding of operation becomes a difference in the editor, to accept |

## The files

| File | Holds |
| --- | --- |
| `index.html`, `prototype.css` | The frame and the look |
| `data.js` | The made-up world: sources, tables, assets, rows, people, and what the assistant drafts |
| `core.js` | State and the rules pages share: access, the plan and the computation, drafts and who wrote what, validation, the text of an asset and what it generates, admission |
| `shell.js` | The sidebar, the top bar, routing, and the pieces pages are made of |
| `assistant.js` | The assistant's panel: context, tools, differences, commands; descriptions in place |
| `catalog.js` | The catalog: the tree, the page of an object and its tabs, lineage, the generated model |
| `editor.js` | The editor of each kind: the form and its text, the problems |
| `metrics.js` | Metrics, the metric page, explore, the basis of a number, query history |
| `govern.js` | Home, change units and review, releases, data checks, access, operations |

The check of a documentation-only change parses these scripts; nothing else of the repository runs them.

## What stands behind it today

Nothing of the front end is built. Chapter 12 of the design says, page by page, what exists behind each one and what does not.
