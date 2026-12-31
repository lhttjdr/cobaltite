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
| Who waits for the PM? | `python3 -I gate.py list <batch>` | any line `PM:`: dispatch now |
| Where does work wait? | `python3 -I flow.py 3` (time in work, age, waits, passed the first time) | skill `pm-methods`: the method for the sign, one change |
| What was forgotten? | `python3 -I batch-check.py <batch>` | each line gets a batch, an owner or an end |
| What decides the end? | `node rebuild-board.js "$(date '+%F %H:%M')" </dev/null` (board, `network-aoe.svg`, `network-aov.svg`) | the critical path goes first; a long activity on it is cut |
| Machines | `~/.cobaltite/pool-watch.sh`, `pool.sh list`, `pool.sh spend` | idle: end it or give it work; overloaded: move work |
| Agents | last write of their transcript against the commands they wait for | silent and waiting for nothing: ask, then take over |

## Plan a batch

Batches are dynamic (user, 2026-12-31): there is no fixed list to plan. At each merge window the batch is the set of tasks already through loops 0 to 3 (ledger README, "Dynamic batches"); work is chosen by `score.py` order among the open tasks, roots before what they cause. A window of about 5 to 25 tasks is the usual size.

1. At most about 25 tasks, in the order of `score.py`, roots before what they cause.
2. The bottleneck is the pool (hours and dollars of the day): design, reading reviews and research are done without it; code that waits is collected so that machines run full. Skill `ec2-round`.
3. Hours of each batch from `estimate_h` × the factor of its kind (`estimates.md`). Tasks above 12 hours are cut.
4. Two tasks that change the same files follow each other; row ids are given out in `row-ids.md`.
5. While a batch is tested, the next one is studied and designed, within the limit.

## After a batch

- Added, closed, in work; returns per task and loop (`returns.tsv`, `gates.tsv`) against the batch before; cost.
- One cause of the largest loss, and one change of a rule, a script or a brief because of it (`estimates.md`).

## Wake: the board never sits still (user, 2026-12-31)

At every dispatch round and progress report run `python3 -I wake.py` in the ledger; a cron fires it every 15 minutes. Every line is handled in the same round: BLOCKED gets a decision, an owner or a drop; STALE (state running/study/design/code/unit/review with no task update and no gate line for `WAKE_STALE_MIN`, default 120, minutes) is checked on disk and re-dispatched, set blocked with the reason, or closed; READY-TO-CLOSE moves to done or into the next window; MOVE-TO-DONE and BAD-STATE are corrected. A task may not stay blocked or quiet over night.

## Generic flow, skill sub-tasks (user, 2026-12-31)

The PM's vocabulary is generic for every kind of task: todo, doing, blocked, merge-queue, done; the kanban shows only these. Software-development sub-tasks (调查/设计/实装/测试 + reviews) are the task-work skill's WBS, tracked in gates.tsv and shown in the WBS/gantt views, never as kanban columns or PM states.
