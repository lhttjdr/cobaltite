---
name: schedule
description: "How the PM of Cobaltite plans and controls all work - burn chart, limit of work in progress, critical path (AOE/AOV), the bottleneck, cutting batches, watching agents and machines. Use when planning a batch, when work does not converge, once a day, and before giving out new work."
---

# Planning and control

Rules: ledger `README.md`, "Convergence". Commands run in `.claude/ledger`.

## Look (at each regular report)

| Question | Command | Act when |
| --- | --- | --- |
| Does it converge? | `python3 -I burn.py` (added, closed, open in 24 h; `burn.svg`) | more added than closed: no new work, finish and close first |
| How much is in work? | the column `in work` of `burn.tsv` | above 40: nobody starts anything |
| Who waits for the PM? | `$PM wake` (skill `pm-service`) | each line: deal with it now |
| Where does work wait? | `python3 -I flow.py 3` (time in work, age, waits, passed the first time) | skill `pm-methods`: the method for the sign, one change |
| What was forgotten? | `python3 -I batch-check.py <batch>` | each line gets a batch, an owner or an end |
| What decides the end? | `node rebuild-board.js "$(date '+%F %H:%M')" </dev/null` (board, `network-aoe.svg`, `network-aov.svg`) | the critical path goes first; a long activity on it is cut |
| Machines | `~/.cobaltite/pool-watch.sh`, `pool.sh list`, `pool.sh spend` | `pool.sh spend` `usd >= 40` (Tokyo day): no new machine (no `pool.sh up`, decline the `MACHINE` proposal of `wake`), running ones end as idle, authors keep to the development machine's small targeted checks (`ec2-round` §1), say it in the report; idle: end it or give it work; overloaded: move work |
| Agents | last write of their transcript against the commands they wait for | silent and waiting for nothing: ask, then take over |

## Plan a batch

Batches are dynamic (user, 2026-12-31): there is no fixed list to plan. At each merge window the batch is the set of tasks already through loops 0 to 3 (ledger README, "Dynamic batches"); work is chosen in the order of `$PM next` among the open tasks, roots before what they cause. A window of about 5 to 25 tasks is the usual size.

1. At most about 25 tasks, in the order of `$PM next`, roots before what they cause.
2. The bottleneck is the pool (hours and dollars of the day): design, reading reviews and research are done without it; code that waits is collected so that machines run full. Skill `ec2-round`. At 40 USD of the day's spend (`pool.sh spend`) no machine is started until Tokyo midnight: the pooled builds wait their turn and the work goes on with the development machine's small targeted checks; the PM reads `pool.sh spend` before every `pool.sh up` and before answering a `MACHINE` line of `wake`.
3. Hours of each batch from `estimate_h` × the factor of its kind (`estimates.md`). Tasks above 12 hours are cut.
4. Two tasks that change the same files follow each other; row ids are given out in `row-ids.md`.
5. While a batch is tested, the next one is studied and designed, within the limit.

## After a batch

- Added, closed, in work; returns per task and loop (`returns.tsv`, `gates.tsv`) against the batch before; cost.
- One cause of the largest loss, and one change of a rule, a script or a brief because of it (`estimates.md`).

## Wake: the board never sits still (user, 2026-12-31)

At every dispatch round and progress report run `$PM wake`; a cron fires it every 15 minutes. Every line is handled in the same round, the first ones first; a task may not stay blocked or quiet over night:

| Line | What the PM does |
| --- | --- |
| `SWITCH`, `FOREIGN`, `BACKUP`, `COPY` | The service itself: what the line says, at once |
| `TAKEOVER` | Was it not you: tell the user |
| `MACHINE` | Its action, or the start which the dispatcher proposes |
| `BLOCKED`, `RESUME` | A decision, an owner or a drop; `RESUME`: what it waited for is over |
| `LOST`, `DEAD-RUN`, `STALE` | `$PM resume <member>` and write to the agent; look at worktree and commits first. Gone: `resume --new`, or `withdraw` and another one |
| `RETURNED`, `NOBODY` | Dispatch the author; the line says what the dispatch would refuse |
| `CAUSE` | Find the common cause of the returns, `$PM cause`, then dispatch |
| `REVIEW` | Dispatch the reviewer |
| `CLOSE`, `JOIN` | `state … merge-queue`; join it into `next`, then `joined` |
| `RED`, `BOX` | The repair, or out of this delivery; at the hard stop everything that is not green goes out |
| `GOAL`, `REPORT` | The goal of the sprint; its report, which is yours |
| `PAUSED` | Nothing, but look once a day whether it still waits for the right thing |

## Generic flow, skill sub-tasks (user, 2026-12-31)

The PM's vocabulary is generic for every kind of task: todo, doing, blocked, merge-queue, done; the kanban shows only these. Software-development sub-tasks (调查/设计/实装/测试 + reviews) are the task-work skill's WBS, tracked in gates.tsv and shown in the WBS/gantt views, never as kanban columns or PM states.
