---
id: T1314
title: Case rows which say yes for a way that no test drives
short: 用例表写着已测、其实没有测试的行
state: blocked
wait_reason: "暂停：先做更急的，按优先级轮到时接着做"
priority: high
size: S
estimate_h: 5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1314
branch: t1314
depends: [T1304]
claims: []
progress: 85
batch: -
---

## Brief

The external design rests on rows which nobody runs. Found by tools/dev/ways.py (T1304): 111 old rows, 70 of them in procobol-host-variables (compiled yes), the list is selfcheck/T1304-old-rows.txt; and 14 rows of delivery 306 (MFL-035 to 041, 050 to 054, CALLS-1850, STR-189). For each: drive the way in a test, or write the truth into the row. A red one is a defect: tell the PM. Pro*COBOL and Micro Focus tables first. ways.py --confirm prints them.

Also: the guide lookups by first match (found.md, 2026-12-31, review of T0702) are converted to `only()`.

## Log

- 2026-12-31 21:19 the 70 Pro*COBOL rows name tests of cobaltite-interp/tests/sql/cases.rs: new binary cobaltite-cli/tests/sql_compiled.rs includes them (as Java does) and runs each program compiled.
- 2026-12-31 21:46 first run of sql_compiled: 493 of 508 tests alike; of the 15 none is a defect (7: only `cobaltite sql` goes on there, 3: documented limits of compiled programs, 5: the harness). The values are compared by the message of an answer which no value fits. New programs groupvalues.cbl and groupvarchar.cbl pass with the database, run and compiled. ways.py: 0 errors (was 123). Second run started.
- 2026-12-31 22:46 not committed yet, all in the worktree: waiting for the pool since 22:05. Green so far: interp sql 514 of 516 and compiled 509 of 511 (the same 2, tests of this task with wrong items, corrected), mf_record_locks, file_cases (5 new), call_cases, compile (4 new), user_function_cases, library_routines, unspecified, json, rules, source_cases, strings_cases, hitachi_cases, two_runs, check_for, design_cases, manual_pages. Left: these 2, guide_directives, Oracle (groupvalues in Java, method4for, T0526 and T0571 compiled), precheck, commits.
- 2026-12-31 23:38 handed back: no place in the pool since 22:28. Own waiting runs stopped. Nothing committed.
- 2026-12-31 23:51 review by reading returned, 13 points: P1 to P9 and P11 corrected in the worktree, which stands on batch308 (6433c349e0) now. Not compiled yet: no machine. P13 looked at after the merge: the rows are unchanged.

## Where it stands

- Uncommitted: 59 files in the worktree; copy in selfcheck/T1314-logs/uncommitted.patch (against bea9978514).
- Next: selfcheck/T1314-logs/left-corrected.sh, left-oracle.sh (each takes the log as argument), local-run.sh rules and check cobaltite-cli, merge main (delivery 308 has tests/only too), precheck, commits by table, gate.py submit.
- Blocked: a pool machine; selfcheck/T1314-points.md is missing, gate.py takes no hand-over without it.

## Time

- 2026-12-31 21:16 → 2026-12-31 23:38 procobol (about 60 of it waiting for the pool)
- 2026-12-31 23:43 → (open) procobol

## Result

Not finished. ways.py: 123 errors before, 0 now, in the uncommitted tables. No defect of the product found by the ways driven so far.

## Notes for others
- 2026-12-31 23:38 pm: blocked: waits for a large machine with Oracle (00:05); the worktree is kept; a reviewer writes T1314-points.md meanwhile.
