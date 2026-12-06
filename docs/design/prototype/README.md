# Prototype of the product

A clickable prototype of [the product design](../product.md). Open `index.html` in a browser. There is no server and nothing to install.

Everything in it is made up: the people, the grants, the metrics, and the few rows the numbers are computed from in the page. Nothing is sent anywhere, and what is changed is forgotten on reload. Its words are Chinese; the design document is in English with a Chinese translation.

It is for deciding how pages read and flow. It is not the start of the front end's code.

## A tour

The switch at the top right signs in as another person. Start as each of these:

| Sign in as | Try | Shows |
| --- | --- | --- |
| 林珂, analyst | Ask 已付赔款 by 区域 | A row-level scope: only 华东 comes back, the filter offers only 华东, and the basis of the number records the scope |
| 林珂 | Ask with 实时 as the needed freshness | A refusal that says why each implementation does not fit |
| 周岚, business owner | 工作台 → CU-13 → 打开表单 | A business metric edited as a form, validated while typing, with its text beside it; then 校验, 提交评审 |
| 沈拓, data engineer | 工作台 → 新建技术指标, add a filter | Differences from the primary computed as it is configured; a difference of logic cannot be saved without the author's words |
| 顾衡, release approver | CU-12 → 批准; 发布 → 发布为新版本 → 使生效 | A release is not in effect until it is put into effect; then 已付赔款 has two implementations, and asking with 实时 chooses the second |
| 顾衡 | 发布 → 回滚到此版本 | Rolling back is putting an earlier version into effect |
| 白露, domain owner | 访问 → grant a metric with a scope; 以他人身份查看 | Grants by metric and by rows; seeing exactly what another sees, under a banner, with an audit entry |
| 魏川, operator | 运维 | How calls ended, and no number of any metric |

After 顾衡 has put the new version into effect, sign in as 林珂 and ask 已付赔款 with 实时: the realtime implementation cannot be held to a scope by region, since its view has no such field, so the query is refused and no unscoped number is shown.

Adding `?user=<id>` to the address starts as that person: `lin`, `zhoulan`, `shentuo`, `guheng`, `bailu`, `weichuan`.

## What stands behind it today

Nothing of the front end is built. Chapter 9 of the design says, page by page, what exists behind each one and what does not.
