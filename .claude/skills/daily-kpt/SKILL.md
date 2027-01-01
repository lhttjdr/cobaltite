---
name: daily-kpt
description: 每日 KPT 振り返り (daily KPT retrospective) — the process-coach's short written retrospective at the end of each one-day sprint, in Japanese KPT form with a check of yesterday's Trys. Use every day at the sprint close (08:47 JST, before the 09:00 close), or when the PM asks for a KPT.
---

# 每日 KPT 振り返り

sprint 是一天（09:00 到次日 09:00）。每天 08:47 由 process-coach 做一次**短、书面**的振り返り，写在 `.claude/ledger/sprints/<sprint 日期>.md` 的 `## KPT` 一节里。不开会、不念状态（看板上有）；只写结论、数字和要改的事。

## 步骤（10–15 分钟）

1. **先查昨天的 Try**：读前一天的 sprint 文件（或 `sprints/<date>-retro.md`）里的每一条 Try：做到了吗？负责人做了什么？可量检查点的数字变了没有（变了多少）？每条标 `→ 做到 / 部分 / 未做` 并给出数字或证据；未做的写原因（人没空、依赖没到、预算不够…）。
2. **取今天的数字**（不凭记忆，从服务与文件读）：
   - `tools/pm/pm -t <PM token> sprint show <日期>`：选定/完成/未做；
   - `list --state done --all`（或 sprint 里 done 的）：今天完成的任务数；`returns.tsv` 或 `pm show`：今天的退回次数与原因；一次通过的任务比例；
   - 交付：`pm delivery show B###`（哪天推的、花了几轮）；
   - 估算：`estimates.md` 最近的 factor、偏差大的任务；
   - 卡点：`wake --all`（BLOCKED / LOST / 等机器 / 等审查）；
   - 花费：`~/.cobaltite/ec2/pool.sh spend`、token 用量（服务或 `usage`）、按任务的成本；
   - 机器：`pm machines`（用了几台、浪费的时间）。
3. **写 KPT**（各最多 3 条，结论先行，一段一事，中文；数字带依据）：
   - **Keep**：今天有效、要继续的做法（每条一句，可带数字）。
   - **Problem**：今天的问题（每条：现象 + 数字/证据 + 影响），按影响从大到小。
   - **Try**：明天要改的事，每条含：做什么、**负责人**（成员名（角色），如 林舟（运行时工程师））、**任务号**（PM 在服务里建，或在 sprint 里由 PM 转成任务）、**可量检查点**（明天用哪个数字判断做到了）、**复查日**（通常是明天）。Try 不超过 3 条；没有把握的不要凑数。
4. **落盘**：
   - 把 `## KPT <日期>` 一节写进 `.claude/ledger/sprints/<日期>.md`（追加在文件末尾；不要改动文件中其它人的段落）。
   - 发布到 PM 服务的知识库：同一节写成一页（标题 `KPT <日期>`，挂在对应 sprint 下面；有图/日志就用 file server 上传并在页里链接）。服务还不能写页面时，台账文件是工作文本，在 sprint 页里链接它。
   - 每条 Try 对应一个任务：若服务里还没有，写明建议的标题与范围，交给 PM 建（PM 是建立任务的负责人）；已存在的写任务号。
   - 回报 PM：一行结论 + Try 清单（每条一行：负责人、任务号、检查点）。

## 约束

- 只依据读到的数字；估计不写成事实，缺口不猜。
- 不写历史（"以前…"）；写现在与明天。
- 不在 KPT 里重述看板上已有的状态清单。
- 没到 sprint 结束（09:00）之前不提前结束 sprint；KPT 写在结束前约 15 分钟，作为 sprint 收尾的一部分。
