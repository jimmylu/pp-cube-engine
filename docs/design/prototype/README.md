# Prototype of the product

A clickable prototype of [the product design](../product.md), version 0.2. Open `index.html` in a browser. There is no server and nothing to install.

Everything in it is made up: the people, the grants, the tables and their profiles, the metrics, and the few rows the numbers are computed from in the page. Nothing is sent anywhere, and what is changed is forgotten on reload. Its words are Chinese; the design document is in English with a Chinese translation.

There is no model behind it either. What the agent suggests, asks and does is written beforehand in `data.js`, and the pages say so where they show it.

It is for deciding how pages read and flow. It is not the start of the front end's code.

## A tour

The switch at the top right signs in as another person, or as the authoring agent. Adding `?user=<id>` to the address starts as that actor: `lin`, `zhoulan`, `shentuo`, `guheng`, `bailu`, `weichuan`, `agent`.

### From a table to a release

| Sign in as | Try | Shows |
| --- | --- | --- |
| 沈拓, data engineer | 建模: the chain, then a data source and a table | Structure and profile and no row of data; what the profile suggests; a sensitive column that cannot become a field |
| 沈拓 | On a table: 让智能体起草, then 采纳 or 不采纳 each suggestion | A dataset drafted by a person and an agent together: every suggestion with its source and how sure it is; what is taken is marked until 确认 |
| 沈拓 | The five tabs of the dataset; choose a grain that is not unique | Findings as you edit, the data checks it will be put to, its text, and the cube it will generate |
| 沈拓 | An analysis view: take and leave join paths | What the view offers, the dimensions it cannot reach and what follows, and the Cube view it will generate |
| 沈拓 | 建模 → 生成的模型; 血缘 | The files a release writes; what depends on a node and what changing it affects |
| 沈拓 | 首页 → 交给智能体 | A run step by step, with a bounded repair, ending in a change unit in draft |
| 沈拓 | That change unit: 谁写的, then 我都看过了，全部确认, 回答 the question, 校验, 运行数据检查, submit | It cannot be submitted while something an agent wrote is unconfirmed or a question is unanswered |
| 顾衡, release approver | The change unit: difference, who wrote, impact, checks → 批准 | A review that starts from how the change was written |
| 顾衡 | 发布: the admission checks → 发布为新版本 → put it into effect | Admission in three groups; a release is not in effect until it is put into effect; the record of a release; rolling back |

### Asking, and access

| Sign in as | Try | Shows |
| --- | --- | --- |
| 林珂, analyst | Ask 已付赔款 by 区域 | A row-level scope: only 华东 comes back, the filter offers only 华东, and the basis of the number records the scope |
| 林珂 | 我的查询 | Every number has a number of its own, and its basis can be opened later |
| 林珂 | A metric that is not granted: 申请访问 | Its name and definition and nothing of its data; a request with a reason |
| 白露, domain owner | 访问 → 申请: grant with the group's scope; 授权; 以他人身份查看 | Grants by metric and by rows; a request answered; seeing exactly what another sees, under a banner, with an audit entry |
| 林珂, after the new version is in effect | Ask 已付赔款 with 实时 | The realtime implementation's view has no field for region, so it cannot be held to her scope: the query is refused and no unscoped number is shown |
| 顾衡, after the new version is in effect | Ask 已付赔款 with 实时 | The second implementation answers, and the page says why before it runs |

### Metrics, agents, operation

| Sign in as | Try | Shows |
| --- | --- | --- |
| 周岚, business owner | 建模 → a business metric; ask the agent | A dictionary entry as a form with its text beside it; entries that look alike |
| 沈拓 | A new technical metric with a filter on an input | Differences from the primary computed as it is configured; a difference of logic cannot be submitted without the author's words |
| 编写智能体 (`?user=agent`) | 建模, 变更 | An actor with a list of tools: it drafts, validates and proposes; nothing approves, and 发布 and 访问 are not there |
| 魏川, operator | 运维 | Services, executions by number, data check reports, agent runs; how calls ended, and no number of any metric |

## The files

| File | Holds |
| --- | --- |
| `index.html`, `prototype.css` | The frame and the look |
| `data.js` | The made-up world: sources, tables, assets, rows, people, and what the agent says |
| `core.js` | State, the plan and the computation in the page, the frame of every page, routing |
| `metrics.js` | Catalogue, metric page, explore, basis, my queries |
| `model.js` | The chain, sources and tables, the editors of dimension, dataset and view, generated model, lineage |
| `define.js` | The editors of business metric, technical metric and baseline |
| `changes.js` | Home, an agent's run, change units, review, admission, releases |
| `access.js` | Grants, requests, roles, service accounts, view as, audit; operations |

The check of a documentation-only change parses these scripts; nothing else of the repository runs them.

## What stands behind it today

Nothing of the front end is built. Chapter 12 of the design says, page by page, what exists behind each one and what does not.
