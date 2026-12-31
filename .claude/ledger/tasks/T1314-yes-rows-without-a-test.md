---
id: T1314
title: Case rows which say yes for a way that no test drives
short: 用例表写着已测、其实没有测试的行
state: doing
priority: high
size: S
estimate_h: 5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1314
branch: t1314
depends: [T1304]
claims: []
progress: 0
batch: -
---

## Brief

The external design rests on rows which nobody runs. Found by tools/dev/ways.py (T1304): 111 old rows, 70 of them in procobol-host-variables (compiled yes), the list is selfcheck/T1304-old-rows.txt; and 14 rows of delivery 306 (MFL-035 to 041, 050 to 054, CALLS-1850, STR-189). For each: drive the way in a test, or write the truth into the row. A red one is a defect: tell the PM. Pro*COBOL and Micro Focus tables first. ways.py --confirm prints them.

Also: the guide lookups by first match (found.md, 2026-12-31, review of T0702) are converted to `only()`.

## Log

- 2026-12-31 21:19 the 70 Pro*COBOL rows name tests of cobaltite-interp/tests/sql/cases.rs: new binary cobaltite-cli/tests/sql_compiled.rs includes them (as Java does) and runs each program compiled.
- 2026-12-31 21:46 first run of sql_compiled: 493 of 508 tests alike; of the 15 none is a defect (7: only `cobaltite sql` goes on there, 3: documented limits of compiled programs, 5: the harness). The values are compared by the message of an answer which no value fits. New programs groupvalues.cbl and groupvarchar.cbl pass with the database, run and compiled. ways.py: 0 errors (was 123). Second run started.
- 2026-12-31 22:46 not committed yet, all in the worktree: waiting for the pool since 22:05. Green so far: interp sql 514 of 516 and compiled 509 of 511 (the same 2, tests of this task with wrong items, corrected), mf_record_locks, file_cases (5 new), call_cases, compile (4 new), user_function_cases, library_routines, unspecified, json, rules, source_cases, strings_cases, hitachi_cases, two_runs, check_for, design_cases, manual_pages. Left: these 2, guide_directives, Oracle (groupvalues in Java, method4for, T0526 and T0571 compiled), precheck, commits.

## Time

- 2026-12-31 21:16 → (open) procobol

## Result

## Notes for others
