# Work ledger

Shared by the PM and every agent so that they work in step. Absolute path, reachable from every worktree:
`/home/demo/Workspaces/koopa-rs/.claude/ledger/`. It is in git; who commits it: see "The ledger in git".

| File | Who writes | What |
| --- | --- | --- |
| `board.md` | PM only | Overview of all tasks, batches, decisions waiting for the user |
| `network.md`, `network-aov.svg`, `network-aoe.svg` | generated | AOV, AOE and critical path of the open high tasks, built with the board. Frontmatter: `depends` (must be finished before), `after` (only an order: same files), `short` (plain Chinese name) |
| `tasks/T####-<slug>.md` | PM creates; the owner agent updates | One task: brief, claims, log, result |
| `ec2.md` | Anyone using the EC2 box | Who is using the build machine right now |
| `gates.tsv` | `gate.py`, PM only | Each hand-over, pass and return of the three loops ("Stages") |
| `row-ids.md` | PM only | Ranges of case-table ids given to open tasks: a brief names the range, nobody takes the next free one |
| `estimates.md` | PM only | Sizes, calibration factors, throughput, history of estimate vs actual, retrospectives |

## Task file

```
---
id: T0007
title: Micro Focus pointer dereferencing in the interpreter
owner: runtime-engineer
priority: high          # high | medium | low
size: M                 # S | M | L  (XL is split before dispatch); see estimates.md
estimate_h: 2.5         # active hours, already multiplied by the calibration factor
actual_min: 55          # sum of the closed sessions under "## Time"
progress: 40            # percent of the task done, by the owner, with its basis in the log
started: 2026-12-21 22:10
finished:
state: running          # planned | running | review | ready-to-merge | merged | blocked | dropped
worktree: /home/demo/Workspaces/koopa-rs-mf-pointers
branch: mf-pointers
depends: [T0006]
claims:                 # paths this task may change; others stay out of them
  - crates/cobaltite-interp/src/pointer*.rs
  - crates/cobaltite-interp/tests/mf_pointers.rs
evidence:               # manual page IDs the work rests on
  - Visual COBOL 10.0 la9sNSuv1cVrJ577_SFSKA
commits: []
updated: 2026-12-21 22:10
---

## Brief
(written by the PM: goal, starting points, what is ruled out, definition of done)

## Time
- 2026-12-21 22:10 → 23:05 runtime-engineer (55 min)
- 2026-12-22 09:30 → (open) runtime-engineer
(one line per work session; only time an agent was actually working)

## Log
- 2026-12-21 22:10 runtime-engineer: started; read …
(append only, newest last, absolute times, one line each)

## Result
(written by the owner when done: commits, tests run and their numbers, docs changed, open points)

## Notes for others
(requests to the PM or to other tasks; the PM relays them)
```

## Rules for every agent

1. At the start, read your task file and `board.md`. Work only on that task, in its worktree.
2. Set `state: running` and add a log line. Keep `updated` current.
3. Before changing a path outside your `claims`, check the claims of tasks that are `running` or `review`. If another task claims it, do not edit; write the need under "Notes for others" and set `state: blocked`.
4. Log each meaningful step: evidence found, commit made, test run with its numbers, problem hit.
5. Never edit another task's file or `board.md`. Ask through "Notes for others", in a line or two with paths, not pasted content (`.claude/rules/handoffs.md`).
6. At the end: fill in "Result" and `commits`, and set `state` to `review` (done, needs review), `blocked` (why, in the log) or back to the PM with the reason. A task is not `review` while its tests are red or its docs are missing.
7. EC2: see `ec2.md`.
8. Time: take times with `date "+%Y-%m-%d %H:%M"`, never guess them.
   - At the start of your work, add a session line under "## Time": `- <now> → (open) <agent>`. Set `started` if empty.
   - Whenever you log a step, the time of that log line is your proof of activity.
   - At the end (done, blocked, or handing back), close your line: `- <start> → <now> <agent> (<minutes> min)`, and add the minutes to `actual_min`. Set `finished` when the task is done.
   - Waiting for EC2 tests while you watch them counts as work. Time with no agent running does not: waiting for the user, for a dependency, for a manual, sessions closed, rate limits, the machine off.
   - Update `progress` (0–100) with each meaningful step, and say in the log what it is counted by (tests passing, specs done, steps of the brief).
   - If the size is clearly wrong (e.g. an M turns out L), say so in the log at once with your new estimate of the remaining hours: the PM re-plans with it.

## Rules for the PM

- Assigns the next free id (highest in `tasks/` + 1), writes the brief and the claims before dispatching.
- Gives every task a size and `estimate_h` before it is dispatched (raw guess × the factor of its kind in `estimates.md`).
- Closes sessions left `(open)` by an agent that ended without closing: the end is the time of that agent's last log line, never the time the PM noticed. Gaps between sessions are downtime and are not counted.
- Rebuilds `board.md` from the task files after every dispatch and report.
- Moves tasks to `ready-to-merge` after review, and to `merged` after the batch is pushed. Merged and dropped task files move to `tasks/done/`.
- **Generic PM flow vs the software skill's WBS sub-tasks** (user, 2026-12-31): the PM controls a generic flow that fits any kind of task — `todo` (待办) → `doing` (进行中) → `blocked` / `merge-queue` (确认中：交付已过子任务检查，等窗口确认后合并) → `done`; nothing software-specific belongs in the state or on the kanban. A software-development task's inner process — its WBS sub-tasks 调查 study, 设计 design, 实装 code, 测试 unit and the review of each — is defined and controlled by the development skill (task-work + gate.py), tracked in `gates.tsv`, and shown only in the WBS and gantt views and the task detail. The PM's board cards show the generic state alone; the PM only moves the card.
- **Task states are flow only** (user, 2026-12-31): a task's `state` is one of `todo` (待办), `doing` (进行中), `blocked` (阻塞), `merge-queue` (确认中：交付已过子任务检查，等窗口确认后合并), `done`/`merged`/`dropped` (closed). The PM owns the state; agents never write `state:`. The loops — study, design, code, unit and their reviews — are the task's WBS sub-tasks (`wbs.py` writes `wbs-tasks.md` with owner and state of each, read from `gates.tsv`), not states; the board shows them as a checklist on the card, never as a column. Old words (`planned`/`open` -> `todo`; `running`/`review` -> `doing`; `ready-to-merge` -> `merge-queue`; `waiting` -> `blocked`) are read as their new value; do not write them.
- **WBS and board are separate** (user, 2026-12-31): `wbs.md` holds the decomposition — a tree of any depth (grouping nodes and tasks, each with `parent:`, T#### or "to cut"), estimates, depends; the board (`board.md`, web, `wake.py`, `progress.py`) holds progress — state, agent, gates, age, alarms. The shared key is the task id; a slice is cut in `wbs.md` first and its task file carries `epic: T####`. A WBS gap (epic with remaining scope and no open slice) is cut at the next planning round.
- Runs `python3 -I wake.py` at every dispatch round and every progress report, and acts on every line in that same round: a BLOCKED task gets a decision, an owner or a drop; a STALE task (no update and no gate line for 120 min) is checked (agent alive, worktree, commits) and either re-dispatched, set `blocked` with the reason, or closed; READY-TO-CLOSE moves to merged if it was in a pushed batch or is taken into the next window; BAD-STATE and MOVE-TO-DONE are corrected at once. A cron runs it every 15 minutes (user, 2026-12-31: T1209 sat blocked 16 h unnoticed).

## The ledger in git

Since 2026-12-22 `.claude/` is in git (agents, rules, ledger), except `settings.local.json` and `worktrees/`.

- (a) Agents write the ledger only at its absolute path in the main checkout,
  `/home/demo/Workspaces/koopa-rs/.claude/ledger`, and never commit `.claude/` in a task branch.
- (b) merge-tester drops changes to `.claude/ledger` that come from task branches.
- (c) The PM who owns the board commits `.claude/ledger` on main with each batch merge (`git add .claude/ledger`);
  other PM sessions do not commit ledger files.
- (d) A worktree made from main contains a copy of `.claude/ledger`. That copy is ignored: nobody reads or writes it.
- (e) Before the fast-forward of a batch, merge-tester commits the ledger changes of the main checkout; if it did not,
  the board owner commits them right after the push.

## Stages (user, 2026-12-29)

Four loops for each task, in this order, and then two for its batch. The PM owns them: hands work to its review, records each step with `gate.py`, and lets nothing into the next loop without a pass.

| Loop | Work | Review | Passed when |
| --- | --- | --- | --- |
| 0 study | `task-investigator`: `studies/T####.md`: pages, what the code does today and where, neighbours, affected programs, assumptions, size and cut | `feasibility-checker`: proves or refutes the assumptions, judges the cut | Every assumption the first slice rests on is proved, and the slice can be done alone |
| 1 design | `internal-designer`: internal design (`design/<area>.md`) and case table, no product code | `design-reviewer`, by reading | Nothing is left to change |
| 2 code | The engineer of the area: product code, tests, docs from the passed design; not compiled yet | `rules-reviewer`, against the design and each row of the table | Nothing is left to change |
| 3 unit test | The same engineer: compile, and the tests of the rows of the task, in the pool | `test-reviewer`, on the logs | Every row of the table has a test that ran, counts are as expected, nothing skipped, and expected results come from the page |


| Loop of the batch | Work | Review | Passed when |
| --- | --- | --- | --- |
| 4 integration cases | `integration-designer`, while the tasks are coded: `it/B###.md`: where the tasks meet each other and the rest | `design-reviewer` who reviewed none of these pairs alone | Each pair of tasks that shares a statement, a table, a file or a page has a case or a reason why not |
| 5 integration test | `merge-tester`: the merged tree, all suites, the cases of loop 4 | `test-reviewer`, no author of the batch | Everything ran at full size, every red result has its owner, none is left |

**Unit test and integration test are two things** (user, 2026-12-29):

| | Unit test (loop 3) | Integration test (loop 5) |
| --- | --- | --- |
| Question | Does the task do what its design says? | Do the tasks hold together, with each other, with all that existed, with the guide and with real databases? |
| Expected from | the internal design and its case table | the pages, the guide (`docs/using`), `it/B###.md` |
| Scope | the rows of the task (`COBALTITE_CASES=<ids>`, tests of the changed files: `tools/dev/tests-for.py`) | the whole workspace, `three_ways`, golden and NIST at full size, Oracle, MQ, ODBC, oldest Rust, Windows |
| How often | after each change, many times a day, seconds to minutes | once for a batch; afterwards only what was red and what the correction touches; whole again when the code of a common place changed |
| When | as soon as loop 2 has passed | at each merge window (user, 2026-12-31): as soon as about 5 tasks have passed loop 3, or the oldest ready task has waited long; the batch is formed then from whatever is through |
| Where | several tasks share a machine, or a joined tree; the scope stays that of the task | fresh machines, the merged and committed tree |
| A red result | back to design or code of this task | the owner is found first: a task (design or code), or the merge; the case that shows it is added to the unit tests of that task, so that it is seen there next time |

- No whole suite in loop 3, no single row corrected by hand in loop 5. `gate.py submit B### it` is refused until every task the batch was formed with has passed its unit test.
- After loop 0 the PM decides: go, cut into tasks, a root task first, or not at all; and settles the decisions the study names BEFORE the design starts. A design whose ground turns out wrong goes back to the study.
- Loop 0 is not for small tasks (`small:`) and not for tasks whose design had begun by 2026-12-29 23:36.
- The roles are separate people (user, 2026-12-29): the designer does not write the code, the reviewer of the design does not review the code, nobody reviews the own work. `gate.py` refuses it. What the implementer has to ask is a gap of the design: the answer goes into the design, not into a message.
- Only a small task (tests, a line without a change of behaviour) may keep one author: `small:` at the start of the text of `gate.py submit`; the reviewers still differ.
- Two reviewers of one kind on one task are two people: the second one signs with a letter (`design-reviewer-b`), and says in the text which agent it is. Never to pass one's own work or both study and design.
- A row added by the task never says `not looked at`: it says how check, lint and graph go there. For a group of rows one tested statement in the design is enough ("the graph does not depend on the length"), and the rows point to it.
- "Go with changes" is a return: the changed work is read again. The next round reads the points and all that changed.
- The PM passes none of them.
- A red test is not simply corrected. Page, design and code are compared first, and the fault is named: the design is wrong or silent → back to loop 1; the code or the test does not follow the design → back to loop 2. Then forward again through each review. A slip which only the compiler finds (type, import, name) is corrected in loop 3 and told in the result.
- A change of the design after its pass reopens loops 2 and 3; a change of the code reopens loop 3.
- The points of the review are written before the work and go to the author with the task (user, 2026-12-30): `selfcheck/T####-points.md`, by the checker of the study for the design, completed by the later code reviewer for the code. No study passes and nothing is handed over without them.
- Passed at the first review is the aim, and by better work, not by a lower bar (user, 2026-12-30): `gate.py submit` takes no design and no code without its self-check with proof (`selfcheck/`, skill `task-work`). Measure: share of first reviews passed, by loop, in each retrospective; no reason for a return is taken off the list to better the figure.
- The second return of one loop: before the next round the PM finds the cause (brief, missing page, task too large, author) and changes that.
- `python3 -I gate.py list <batch>` after each report: what it names as "PM" is done in the same turn. `gate.py check <batch>` is green before the integration test, `gate.py push <batch>` before the push. Joined trees may be compiled earlier only from tasks which passed loop 2.
- Research, docs or tools without product behaviour: loop 1 is the brief, passed by a reviewer together with the work.

## Designs in work

`design-snapshot.sh` keeps the design files of every task in work, uncommitted ones too, as commits of `refs/design/<worktree>` (`git show refs/design/<worktree>:design/<page>`). The PM runs it with each progress report. They reach main with the batch.

## Convergence (user, 2026-12-29: tasks were added faster than closed)

- **A sprint is one day; a delivery is one push** (user, 2026-12-31; from the sprint of 2027-01-01 on, delivery 306 is finished the old way). The two were one word before, and the board could not be read. Reference: `../skills/pm-methods/references/scrum-guide-2020.md`.
  - **Sprint** (`sprint: 2027-01-01`): fixed length, 09:00 to 09:00, the next one starts at once. At its start the PM writes one Sprint Goal and chooses the tasks for it from the backlog in `score.py` order, as many as the last sprints really finished, and tells the user. The goal does not change in the sprint; the scope may, when more is learned.
  - **Delivery** (`batch: 307`, B###): tasks which are through are joined, tested, pushed. A sprint has as many deliveries as become ready; no task waits for the sprint's end, and a delivery never waits for a task which is not through.
  - **Done** is only: four loops passed, integration test green, docs of the whole checked, pushed. No part marks.
  - **Not done at the end of the sprint**: the task goes back to the backlog under the same id, with `from_sprint`, its red and its cause, and is ordered again. It is not carried over by itself; begun work usually stands high in `score.py` and is chosen again. A second return to the backlog is a finding for the coach.
  - **End of a sprint**: report to the user (goal reached or not, done of chosen, what goes back), then the retrospective by the agent `process-coach`, which the PM does not write itself. At least one of its proposals is taken up in the next sprint, or the user hears why not.

**When a delivery ends**: its set is fixed at its start (tasks through loops 0 to 3); the integration cases for that set passed their review (`gate.py pass B### itdesign`); the merged tree is committed clean, a compile check of Rust and of the generated Java was green before the full test was started; README and docs were read as one, `precheck.sh --no-tests main` is clean; the full test printed `pm_green=yes` and its output was read; every review of its tasks passed; main was fast-forwarded and pushed and `gate.py push B###` exited 0. Then its tasks move to `tasks/done/` and the board is rebuilt. A task whose red result cannot be repaired in the delivery is taken out at once (its gates stay as they are); the delivery goes on without it.
**How the PM judges "cannot be repaired in this delivery"** (user, 2026-12-31), decided when the red report lands, in five questions; one "no" takes the task out:
1. Is the owner of the red known, and the cause clear after one look (not "still searching")?
2. Is the repair one commit of that task alone, under about an hour for its owner: a test expectation, a sentence, a missing test, a small code fault, with no design loop back?
3. Does it touch no common place that would need the whole full test again, and no other task's rows?
4. Can the owner work on it now (agent alive, not busy elsewhere) and can the corrected tree be rerun in the pool before the delivery's time-box ends?
5. Is this its first repair round in this delivery (a second red on the same point goes out)?
A task taken out keeps the red, its cause and the command to reproduce it in its task file, so the next delivery starts from it. A delivery has a hard stop of 4 to 6 hours: what is not green by then is taken out, whatever the reason.

**Rolling integration into `next`** (user, 2026-12-31: a 17-task join took hours of conflict work): main carries an integration branch `next`. As soon as a task has passed loops 0 to 3 its branch (cut from the current `next` or main) is merged into `next` by `merge-tester` at once, conflicts resolved then, and the tests the change touches run there; nothing waits for a batch to be assembled. A delivery then only does: integration cases for the tasks merged since the last window, the full test on `next`, the docs check, the fast-forward of main and the push. Task branches are always cut from the latest `next`, never from a trial tree. **Join check** (user, 2026-12-31: delivery 306 found in the full test what each join could have shown): after each merge into the integration branch, before the next one, one machine runs the join check, about 15 minutes: `cargo check --workspace --tests`, the generated Java compiled, the tests of `cobaltite-rules`, cli `help`, `unspecified`, `call_cases`, `guide_*`, `flow_trace`, interp and java `micro_focus` and `sql`, and the suites which `tests-for.py` names for the merged task AND for the tasks joined before it since the last push. Red: the merge is taken back or corrected at once, by the one who knows which two tasks met. The full test then confirms, it does not search. **Interface changes** are announced in `interfaces.md` when the design has passed; the design names them ("Interfaces changed", or none), and the reviewer checks the search for their users. **Results between two deliveries**: after the full test `tools/dev/results-between.py <log before> <log now>` names each program with another result of `run`; `0->refused` and other output of a program which ran are read one by one, and `three_ways/results.tsv` is replaced by the new list with each delivery (it was not from 302 to 305). **A delivery reaches main as one commit** (2026-12-31): the tree of `next` is put on main with `git commit-tree` (its message lists the tasks, their commits and the `Changed-results` lines), never by a fast-forward to `next`: `next` had early commits of seven unfinished tasks as ancestors with their content dropped, so that main would have taken those tasks as merged and removed. Before it: for every task in work, `git rev-list --count <branch> --not main` and the same with `--not main next` must be equal, or `next` is not pushed as it is. After it, `next` starts again from main, and a branch which was cut from the old `next` is put on main as one commit (`git merge-tree --write-tree --merge-base <old next commit it has> main <branch>`).

**Size and completion** (user, 2026-12-31):
- A delivery holds at most about 15 tasks (what one full test can carry and the integration designer can cover). It opens when about 5 tasks are through, when the oldest ready task has waited about a day, or when machines are up anyway. No new study or design is given out while more than 5 tasks wait for their push.
- Completion of a sprint: done tasks ÷ chosen tasks, told to the user. The aim is 4 in 5.
- After a sprint below 60 % the next one takes no new work beyond what was begun, and the retrospective names the constraint.

- In work (`running` + `review` + `blocked` with code written) at most 40 tasks. Above it nobody starts new code or a new audit; agents finish, compile, commit. `new-task.py` refuses above the limit.
- Every finding gets its severity and a decision, now or later, from the PM in the turn its report arrives. A line in a list is not a decision (user, 2026-12-29).
- Before a batch is joined, and once a day: `python3 -I batch-check.py <batch>` names tasks in work which no list has.
- Priority is computed, not felt: five marks (consequence, met again, reach, grows if left, goal), points 0 to 100, order by `score.py`. Rule and thresholds: `priority.md`; marks with their ground: `scores.tsv`. In `found.md`: A = 75 and more (now), B = 55 to 74 (next batch), C = below (may wait, with the reason).
- Look before marking: `grep` the place and the cause in `returns.tsv`, `found.md` and the task files.
- A common cause is corrected once at its place, not at each symptom; the tasks it causes are joined to it. Work that would meet it waits for it.
- Cheap (under half an hour while the author has the place open): corrected at once, whatever its class.
- A and what is not corrected at once stand in `found.md` with class and cause. The PM goes through the list at each batch: no A may be left when a batch closes, and any line met a second time becomes an A at once (column "Met": the tasks which met it).
- A wrong result is never closed as a note only: it stays open in `found.md` or a task, and is counted in the reports.
- A loop ends only by a pass ("Stages"), not after a number of rounds. A finding outside the task goes to `found.md`, unless the change brought a wrong result.
- A batch has at most about 25 tasks of one or two areas, and closes when its trees are green. Written code waits for a compile at most half a day: new code is not written while older code has never been compiled.
- The constraint (compiling and testing in the pool) decides the order: the run of the batch goes first, then trees that close the most tasks per hour; agents wait for a machine rather than write more. At most 5 runs on a machine (`pool-run.sh`).
- The live board: `web/` (actix-web, a crate of its own: `cargo build --release` there, allowed on the development machine; the user, 2026-12-29). Start: `systemd-run --user --unit cobaltite-board --collect <web>/target/release/cobaltite-board <ledger> 8765`, then http://127.0.0.1:8765/ (only this machine). Views: Kanban by loop, Gantt, burn, AOE, AOV, table. After a change of the page: `node web/test.js <state.json> <folder>`.
- `burn.py` draws all tasks against closed ones (`burn.svg`); every regular report gives added, closed and open of the last 24 hours from it.
- After each batch: added, closed and in work are reported to the user. When more were added than closed, no new work is given out until it is turned round.

## EC2 time (user decision 2026-12-22)

- Batches are collected for about 2–3 hours, or until a dependency chain needs one; not merged as soon as two or three tips are ready.
- Inside a task, run only the related tests. Golden full only when the task changed a grammar (`*.kg`), preprocessing or `cobaltite-core`; NIST is left to the batch merge test.
- No separate pre-check runs (ec2-runner golden/NIST on a branch); wide-impact changes are covered by the batch full test.
- The batch full merge test itself is never skipped.

## Cost (user decision 2026-12-22: cost management is the PM's job)

- The box is started only for a round with tests due, and stopped as soon as the batch is done; never kept up to reach the 3 h limit. A round that finishes early ends early.
- Collect first, then one round (user, 2026-12-26: "利用率很关键，要攒够任务，集中处理"): tasks are written, self-checked and reviewed without the box; a round is proposed only when about 8 tasks or more wait for tests (or the user asks), all tests start at once, and the batch merge test follows directly. Never for one or two tasks.
- Before a task moves to `done/`, every follow-up its report names is settled in one line of its Log, by the section "Convergence": corrected in the task, a line in `found.md`, or (a wrong result only) a task.
- A task made from a note in an old report or a doc is checked against the current code first (2026-12-26: 6 of 19 were done already).
- Low load is a reason to stop (user, 2026-12-26): when the merge test is done and only one or two small test runs are left (CPU mostly idle), the PM stops the box at once and moves the rest to the next round. New tasks are not sent to the box near the end of a round; tests are collected so that they run together.
- Only the PM runs `box.sh down` (2026-12-23: an agent took the box down while two other tasks still needed it). Agents leave the box up and remove their own line from `ec2.md`.
- Before asking the user to start a box the PM states the expected hours and cost (Spot c7a.32xlarge, Tokyo: about $1.9–2.6 per hour plus 10% tax).
- Research and doc-only tasks run without the box; agents edit while the box starts and do not hold it idle.
- After each round the PM records box hours and estimated cost in the ec2.md log and reports them under 成本 in 进度; month-to-date from `aws ce get-cost-and-usage` when asked or at least daily with work.

## Old todo.md

`docs/todo.md` was deleted on 2026-12-25 (T0578). A brief that cites it means the text at commit ea4d11447: `git show ea4d11447:docs/todo.md`; T0578 Result maps each item to a task or a doc.
