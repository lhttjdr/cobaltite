---
name: daily-scrum
description: 每日站会 (Daily Scrum) — the PM's short stand-ups with the members at work: each gives three lines (done since the last scrum, next, blockers), the PM resolves blockers on the spot and records it. Mandatory: twice per one-day sprint (13:35 and 20:35 JST), because the sprint is 24 h: a sprint being short compresses the intervals, it does not remove the event.
---

# 每日站会（Daily Scrum）

sprint 是一天（09:00 → 次日 09:00），事件压缩但不省略；sprint 缩短，站会间隔也随之缩短：**每个 sprint 两次站会**（13:35 与 20:35，间隔约 7 小时；真实 Scrum 里 10 天 sprint 每天一次即约 10%，24 小时 sprint 按比例约 2–4 小时一次，但每问一次都花成员的上下文，两次是与收益相称的上限，其余时间由 PM 的 15 分钟巡检持续对齐；进度报告随两次站会、KPT 和每次交付推送发出（`.claude/rules/workflow.md`））。
**两次站会必开（mandatory）**：13:35 与 20:35 各开一次，不改时间、不跳过、不合并；错过的一次在当天 `sprints/<date>.md` 的 Problem 里写明，并立即补开一次。
顺序：09:05 Sprint Planning（PM 定目标与任务）→ 13:35 站会 → 20:35 站会 → 批次推送即 Sprint Review（增量被评审并接受）→ 08:35 KPT 振り返り（Sprint Retrospective，见 skill daily-kpt）。

## 步骤（15 分钟）

1. 读在途：`tools/pm/pm -t <PM token> team`、`wake --all`（哪些成员在做什么、卡在哪）。
2. 对每位手上有任务的成员发一条短消息（SendMessage 到其 agent；已结束的成员跳过），只要三行，不要多写：
   - 自 sprint 开始（09:00）完成了什么（一句，带提交/测试数字）；
   - 接下来到 sprint 结束（09:00）做什么；
   - 阻碍是什么（等机器、等评审、等决定、等依赖）。
3. 汇总进 `.claude/ledger/sprints/<sprint 日期>.md` 的 `## Daily Scrum 13:35` 或 `## Daily Scrum 20:35` 一节：每位成员一行，名字后写角色（如 林舟（运行时工程师）） + 阻碍清单；同一节发布到 PM 服务的知识库（sprint 下的一页，或附在 sprint 页里；服务还不能写页面时，台账文件是工作文本，在 sprint 页里链接它）。
4. 当场处理阻碍（这就是站会的产出）：派工/改派、豁免、决定、开关机器、调优先级；不能当场定的写成给用户的一个问题。改派与决定记在任务评论里。
5. 回报用户：**首行**按 skill `schedule`（Every report to the user）的规则——最后一个测试绿之前写当前交付与两个时间：`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`；没有在途交付时写 `当前交付：无；下一批 <B###> <最早>–<最晚>`；最后一个测试绿之后写已推送的提交：`当前交付 B###：已推送 <commit>`（或下一批交付的同一格式 `当前交付：无；下一批 <B###> <最早>–<最晚>`）。其后一行结论 + 阻碍与处理 + 对 sprint 目标的进度（按任务数或估算工时百分比）。同一首行格式用于每次进度报告和推送报告。

## 约束

- 三行一人，不写经过；不重复看板状态。
- 只问在途成员；不打断刚完成正在评审的流程。
- 站会不是评审会：不评审设计/代码，只对齐与清障。
- **检查（复查日 2027-01-03，daily-kpt）：** 读当天 `sprints/<date>.md`，必须有 `## Daily Scrum 13:35` 与 `## Daily Scrum 20:35` 两个标题；当天每份给用户的报告首行符合 skill `schedule`（Every report to the user）的规则：最后一个测试绿之前是当前交付与两个时间（`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`；没有在途交付时 `当前交付：无；下一批 <B###> <最早>–<最晚>`），最后一个测试绿之后是已推送的提交（`当前交付 B###：已推送 <commit>`）或下一批交付（`当前交付：无；下一批 <B###> <最早>–<最晚>`）。标题缺失或首行不符，记 Problem。
