---
id: T1407
title: "Tool: speed is measured in the task, by instruction counts, not first in the delivery"
short: "工具：速度在任务里就测，不等到交付才发现变慢"
state: running
updated: 2027-01-01 13:25
priority: high
size: S
estimate_h: 2
actual_min: 8
progress: 85
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1407
branch: t1407
depends: []
after: []
claims: []
kind: tool
batch: -
phases: [tool]
sprint: 2027-01-01
---

## Brief

- Retrospective of 2026-12-31, improvement 1 (sprints/2026-12-31-retro.md): 308 and 309 were held for hours by a slowdown which a task had brought in.
- `tools/dev/speed.sh <worktree> [<base>]` from time308.py and bisect-check.sh: instructions of `check`, `run`, compiled, Java and `analyze` against the base, both built at paths of one length; at most 10 minutes; `speed.log` into the selfcheck folder. Named in tests-for.tsv for the paths of the operations (ir, interp, llvm, Java runtime) and of the analysis of names (semantics). `gate.py submit ... unit` refuses such a task without its speed.log. Bound 5 % for the delivery, 2 % for a task.
- Dropped if it finds nothing in five deliveries.

## Log

- 2027-01-01 13:17 runtime-engineer: continued in koopa-rs-t1407 (branch t1407, cut at delivery 311 tip 12127c8f56). Found on t1407: 936fa0261c (`tools/dev/speed.sh`, `speed.py`, `speed_test.py`; `=speed` line in tests-for.tsv and the `speed.sh` command in tests-for.py); unstaged speed.py/speed_test.py (functions where an over row grew, via callgrind_annotate); staged but not committed in the worktree: precheck.py/sh/precheck_test.py, AGENTS.md, design/three-ways.md of another change ("a dialect alone in an earlier commit covers no change of the branch", T1282/T1328 trial tree) — left as found, not committed in t1407.
- 2027-01-01 13:20 committed 7b0c5d1c6c in t1407: over-row function attribution; precheck.sh runs speed_test.py (only those 3 lines of precheck.sh committed, via a temporary index, so the other change stays out).
- 2027-01-01 13:23 committed 60ed4a37b8 in t1407: `SPEED_BOUND` env (5 % delivery, 2 % task; was a 2 % constant only though the docstring promised 5 %) and its test.
- 2027-01-01 13:23 local checks green: py_compile, bash -n speed.sh/precheck.sh, speed_test 7/7, tests_for_test 9/9, precheck_test 45/45, tests-for.py --check ("every source file has its tests"), precheck.py text main ok. `speed.py --needed t1407` = base 12127c8f56 with no files (t1407 touches only tools/dev); on t1328/t1340/t1317 it names bases and =speed files; `tests-for.py 0a86b7730b 1433704a5f` names `tools/dev/speed.sh <worktree>`. Proof of unit tests only: the measurement has NOT been run on a pool machine.
- 2027-01-01 13:24 state: blocked on pool (validation pending). `pool.sh list` empty; `pool.sh spend` 44.602 of 45 USD (Tokyo day; resets 00:00 JST); no machine started by me (PM's). Progress 70 %: script, unit tests, tests-for/gate link and precheck wiring committed; validation on known cases and the timing/Java-sensitivity check remain.
- 2027-01-01 13:25 coordinator: the staged files in koopa-rs-t1407 belong to T1407's brief (sent to the previous engineer). Committed them as ba03fb6a9b on t1407: precheck.py/sh/precheck_test.py — a dialect alone in an earlier commit covers no change of the branch (--base-results, results_of_base), AGENTS.md and design/three-ways.md; the tests-for.py changed rows of a *_cases.json were already in 936fa0261c. All local tests green after it (precheck 45, tests_for 9, speed 7, ways/join/branch OK, tests-for --check, precheck.py text main). Worktree clean. Progress 85 %.

## Time

- 2027-01-01 13:17 → 13:25 runtime-engineer (8 min)

## Result

Not finished (validation pending on a pool machine). Commits in t1407: 936fa0261c (speed.sh/speed.py/speed_test.py, =speed in tests-for.tsv, speed.sh command, changed rows of *_cases.json), 7b0c5d1c6c (over-row functions; precheck runs speed_test), 60ed4a37b8 (SPEED_BOUND 5/2 %), ba03fb6a9b (a dialect alone in an earlier commit covers no change of the branch; precheck runs results_of_run on the base when needed).
Local green: speed_test 7, tests_for_test 9, precheck_test 45, ways/join/branch OK, tests-for.py --check, precheck.py text main, py_compile/bash -n.
Not yet run (needs a machine): `tools/dev/speed.sh <worktree> [<base>]` against the known cases; at most 10 minutes; Java rounds sensitivity.

## Notes for others

- No `selfcheck/T1407-points.md`: write it if a review needs points; T1407 is a tool task (phases: [tool]).
- Docs: no repo page names tools/dev scripts (their header text is the doc); AGENTS.md now says the Changed-results rule, `.claude/rules/testing.md` names precheck.sh but not speed.sh — a rule line for speed.sh is for the PM.
- gate.py on main already has `speed_open`; it activates once `tools/dev/speed.py` is on main and uses `speed.git`, `speed.needed(branch)` -> (base, files), `speed.log_says(path, branch)`; signatures match.
- To do when a machine is up (`pool.sh up 16` or `up`): (1) T1268 bug `SPEED_LOG=.../T1407-logs/val-t1268-bug.log tools/dev/speed.sh /home/demo/Workspaces/koopa-rs-t1407a 4a837c29aa` -> expect exit 1, check over ~+5 % (worktree at 5bba4c42af); (2) fix: worktree at 97e809d4dc (t1407b) with base 4a837c29aa (or a3c8c3daec) -> expect exit 0 (within/less); (3) T1409 analyze: worktree at 1433704a5f with base 0a86b7730b -> expect analyze OVER; worktree at 4f8fb538bb with base 0a86b7730b -> within; (4) one unchanged task (e.g. 0a86b7730b vs 26d419d41b, or a small recent task branch touching =speed paths) -> exit 0. Record wall time (<=10 min) and counts; check that the Java rows move with a Java runtime change (rounds MOVES 150/MEMORY 30/WORK 2000 under `-Xint`: JVM startup may dominate; increase java rounds if so). Keep validation logs out of `selfcheck/T1407-logs/speed.log` unless the task itself needs one (T1407's =speed files are none).
