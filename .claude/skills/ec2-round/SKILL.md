---
name: ec2-round
description: The PM's procedure for the build pool and a batch of Cobaltite - start machines by load, share them out, test in parallel, merge the batch, push, end the machines, clean up and write the retrospective. Use when planning, starting or closing a round or a batch merge.
---

# Pool and batch

## 1. Machines

- `~/.cobaltite/ec2/pool.sh up [32|16|8] | list | spend | down <id>`; never another way to launch. At most 7 machines, 3 hours each, 45 USD a day in all (Tokyo day), sparingly (user, 2026-12-30): inside these no approval is needed, the limits themselves are the user's. 0.80 USD an hour with 32 cores, 0.45 with 16, 0.26 with 8. A core costs the same in each size: a small one saves only where a large one would stand half empty. Small: one or two crates, a small change, one thread. Large: full test, the whole Oracle suite, `pool-merge.sh`, several tasks together.
- Stop at 40 USD a day: before every `pool.sh up` the PM reads `pool.sh spend` (JSON `{"day": "YYYY-MM-DD", "usd": N}`, estimate of the Tokyo day). At `usd >= 40` no new machine is started; `pool.sh` itself has no 40 USD check, and its 45 USD spend limit is one of the causes of `up` exiting 3 beside the machine-count cap and a failed `set-desired-capacity` (at 45 USD AWS sets the group limit to 0, `up` exits 3, and running machines are ended mid-run). The 5 USD kept back is for machines already running and a small rerun. Running machines finish and go `down` as soon as idle; with no machine, tasks continue on the development machine with the small targeted checks of `.claude/rules/build-ec2.md` (one crate, `-j 2`, no whole-workspace build), and the report says what waits for the pool. The same read is made when the `MACHINE` proposal of `wake` is answered; below 40 after Tokyo midnight starts are allowed again.
- Start one when tasks are ready to compile, not before. About 3 tasks on a machine of 32 cores, one on a small one (`pool-run.sh` lets 5, 3 or 2 runs in, and 3, 1 or 1 builds); tasks with Oracle together on one, at most 2 with wide builds beside its databases (they take the memory).
- Before a join: `python3 -I .claude/ledger/codes.py` (point codes) and `python3 -I .claude/ledger/rows.py <base> <worktree> ...` (row ids of the case tables) list what two trees have taken.
- No machine for a single task. Tasks are written, reviewed by reading and corrected first; then the tasks of one area are joined in one tree, which is compiled and tested once. Exception: a measurement at Oracle that decides how the code must be. (2026-12-29: about 990 calls for single tasks, over 90 % of the cost; 59 % of the first reviews were returns, so much of it ran twice.)
- Plan the money of a day first: keep back the full test (about 1.50 USD), and start machines for the joined trees in one or two windows.
- Another one when the load stays above 32 or a machine runs out of memory. Fewer when the load is below about 8 for 15 minutes.
- Keep about 1 USD of the day for the full test of the batch.
- After `up` nothing is to be built first: as soon as the tools and databases of the machine are there (at most 10 minutes), runs with `any` are sent to it.
- `up` ends with 3 (limit: the machine-count cap, or at 45 USD the spend limit; a failed `set-desired-capacity` also exits 3; at 40 USD the stop line above has already stopped starts), 4 (no Spot capacity) or 5 (machine started but SSH unreachable after 40 tries, its ID printed): wait or put tasks together; no retry loop.
- `down` as soon as nobody uses a machine; first the last log line of its tasks, since an agent between two commands shows no process. Not the machines this session did not start.

## 2. Batch

- This is the integration test (ledger README "Stages": what it is and how it differs from the unit tests of a task). Dynamic batch (user, 2026-12-31): at the window take every open task which has passed loops 0 to 3, whatever its planned batch, `$PM delivery open` with them (`$PM check <delivery>` must then end with 0), and open the batch's integration cases for exactly this set. A task not through stays open for the next window; nothing waits for it. A tree joined earlier for compiling and for unit tests needs the first two loops. Its cases (`it/B###.md`) are ready before. A task returned late leaves the batch; the full run does not wait for it.
- Rolling integration (user, 2026-12-31): tasks that passed loops 0-3 are already merged into the branch `next` (each at its pass, conflicts resolved then, touched tests run); the window merges nothing new except what was left waiting, runs the whole workspace once on `next` as soon as it compiles, and gives out all failures together.
- A red test whose only difference is an empty `there.cobaltite-writes` is the race of T0875 until that is merged: run it again alone.
- After the last merge, a `docs-writer` checks README and docs of the merged tree as one (`.claude/rules/git-and-merging.md`, "Docs of the whole"). Its corrections go in before the full test; without its report nothing is pushed.
- Before the full test, `tools/dev/precheck.sh --no-tests main` on the merged tree: it is the only place that sees a list which grew or an answer which a merge lost.
- Full test, on a clean committed tree: `POOL_KEEP=3 setsid nohup ~/.cobaltite/ec2/pool-merge.sh <worktree> > /dev/null 2>&1 < /dev/null &`, 20 minutes on 4 machines, 31 on 3 (measured with batch 296); the result is the last line of `~/.cobaltite/logs/pm-latest/summary.txt`. It takes 3 of the 4 places: move the tasks to one machine first, where the next batch goes on meanwhile.
- Beside the full test, not after it: every row of `it/B###.md`, "Suites", which the script does not run (speed against the delivery before on a machine of its own, two_runs alone, ODBC). The PM ticks them off against the plan when the full test starts; delivery 308 lost two hours because the speed row was remembered at the last review (run 6.1 % slower).
- A small fix afterwards: a reduced rerun of what it touches, and compare the trees.
- Main is fast-forwarded and pushed when `$PM check <delivery> --push` ends with 0 (skill `pm-service`), `pm_green=yes`, the output was read, the tested tree is the pushed one apart from the ledger, and every review passed. After the push, on main, `python3 tools/dev/precheck.py case-state <the commit which was origin/main before it>` must pass, and each `run:` line it prints is run once before the machines are ended (skill `task-work`, "Case files and the design").
- Scripts that touch the whole repository run alone, right after a batch and before new worktrees.

## 3. Close

1. `down` what is not in use. Remove merged worktrees and branches.
2. Tasks to `tasks/done/`; `estimates.md`: history, factors, retrospective with at least one change.
3. `ec2.md`: cost of the round.
4. `node rebuild-board.js "<YYYY-MM-DD HH:MM>"` in the ledger folder, commit `.claude/ledger` on main, push. Read the Windows run on GitHub.
5. Report to the user (skill `progress`).

## Never

- Never change or delete files of a build folder (`strip`, `sweep`, `rm` in `~/t-*`) while a run uses it: programs and compilers which have them loaded crash. Free disk only with `pool-run.sh --clean` of finished tasks, or by moving a task.

## Machine size and idling (user 2027-01-02)

- Single-task test steps (precheck, unit, it cases of one task) use a small machine: `pool.sh up 8` or `up 16`. A 32-core machine is for a delivery's full merge test only and is started just in time by `pool-merge.sh`.
- No machine is kept between runs: end a machine as soon as its last run finishes (do not wait for the 3 h expiry). With no full test or integration run in progress, 0 machines is the normal state; test steps of several tasks queue onto one small machine or wait for the next batch.
- The low-utilisation alternative is worse: a 32-core machine at 10 % load costs the full hour. Measure `pool.sh spend` before each `up`.
