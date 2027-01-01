---
name: progress
description: The progress report (进度) of Cobaltite in Chinese - percent done, actual time without downtime, remaining hours and expected finish, deviations, decisions, cost. Use when the user asks for 进度, status or an overview, and at the end of each round.
---

# 进度

In Chinese, conclusion first, short: tables and lists. Read the numbers from the ledger (`$PM next`, `$PM sprint show`, `$PM machines` of the skill `pm-service`; `progress.py` and `estimates.md` in the ledger), not from memory. Rebuild the board first if it is older than the last report.

| 项 | 内容 |
| --- | --- |
| 完成度 | Per goal and per running task: done/total and percent. Goals by estimated hours (sum of `estimate_h` of done tasks ÷ total, running tasks counted by `progress`), with the task count beside it. State the basis, and which tested commits are in main. |
| 实际用时 | Active hours so far (`$PM show <task>`), downtime excluded; per task for those that moved. |
| 关键路径 | From `network.md`: the critical path, its hours, what changed since the last report; a link to it. |
| 剩余与预计 | Remaining estimated hours (× factors); the finish as a date: remaining hours ÷ throughput (active hours per day), with the parallelism assumed. A range while there is little history, and the number of finished tasks the factors rest on. |
| 偏差 | Tasks over their estimate, with the reason and the new estimate. |
| 动态 | What finished since the last report, what runs, what is blocked and why. |
| 待决 | Decisions only the user can make, each as one plain question. |
| 成本 | Always (user, 2027-01-01): `python3 -I cost.py` in the ledger: machines in USD of the day against the limit, tokens of the day (output, cache read), the three tasks which used most. Tokens stay counts: no price is guessed. The PM's own session is not in it: say so when totals are told. |

- An estimate is never presented as a fact, and a gap in the time record is never filled by guessing.
- "Done" means tested and in main. Written but untested, or researched only, is said as such.
- Explain task names in plain words; the user does not know the ids.
