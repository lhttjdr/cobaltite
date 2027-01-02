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

## After a batch: within 1 h of the push (mandatory)

After **every** `$PM delivery push B### --commit <sha>`, within **1 hour** of the push:

1. Append the retrospective to `.claude/ledger/estimates.md`: History rows for each task of the batch (estimate, actual, factor, sessions, why it differed; `n/a` where time is missing), a `## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)` section (median |factor−1|, causes of misses, one change of a rule, a script or a brief), and recompute the factor and throughput tables. Each push gets its own retrospective, also when two pushes fall within an hour.
2. The push time is the `pushed` time of `$PM delivery show B###`; the retrospective's time is the commit time of its change to `.claude/ledger/estimates.md`. The deadline is push + 60 min.
3. Check (review 2027-01-03, daily-kpt): for each delivery pushed on the day, compare `pushed` with the retrospective commit time: all ≤ 60 min; a later or missing retrospective is a Problem.

Also after each batch: added, closed, in work; returns per task and loop (`returns.tsv`, `gates.tsv`) against the batch before; cost. One cause of the largest loss, and one change of a rule, a script or a brief because of it (`estimates.md`).

## Every report to the user: current delivery and two times

Every report to the user (stand-up, progress, delivery push; skills `progress`, `daily-scrum`, `task-flow`) begins with one line: the **current delivery** and **two times** — the earliest and the latest expected time of its push, until its last test is green:

`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`

Between deliveries (no open delivery), or after the current one was pushed, name the next delivery in the same form: `当前交付：无；下一批 B### <最早>–<最晚>`. After the last test is green, name the pushed commit instead of the two times. No report begins with anything else. Check (review 2027-01-03): each report of the day starts with this line.

## Wake: the board never sits still (user, 2026-12-31)

At every dispatch round and progress report run `$PM wake`; a cron fires it every 15 minutes. Every line is handled in the same round, the first ones first; a task may not stay blocked or quiet over night:

The summary line `wake …: … through, not pushed N …`: **N > 0 is a due reminder** — a delivery waits for its push; push at once, and within 1 hour after the push the `estimates.md` retrospective is due (this page, "After a batch"). At every wake run within an hour after a push, check that `.claude/ledger/estimates.md` has the retrospective; if not yet, write it before the hour ends.

| Line | What the PM does |
| --- | --- |
| `through, not pushed` (summary line; and its `! N issues are through and not pushed: no new study or design; open a delivery` warning above 5) | **Due reminder:** push at once; within 1 h after each push write the `estimates.md` retrospective (this page, "After a batch") |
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

## Pipeline: stages overlap across batches (user 2027-01-02)

- The write-back stage (merge, full test, it, docs check, push) is the bottleneck: keep it busy. While batch B_n is in merge/full test/it/docs, batch B_{n+1}'s it-design, code and reviews already run on other files; at most two batches in the write-back stage at once.
- B_{n+1}'s merge and full test may run on their own pool machine while B_n is in it/docs; push order stays B_n then B_{n+1}, and after B_n's push merge the new main into B_{n+1}'s branch before its push.
- Inside the write-back stage run the docs check beside the it cases (docs does not wait for it); use 5-6 pool machines for the full test when wall time matters (pool-merge splits the suites; the longest single suite sets the floor).
- Measure: batch interval = max over stages, not sum; report the write-back queue time (wait for machine, wait for review) at every push retrospect.
