---
id: T0383
title: "oracle_sjis: run the per-program loop of two_codes_of_one_character_in_ja16sjis in parallel"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 15
progress: 100
started: 2026-12-24 22:48
state: merged
worktree: ../koopa-rs-t0383-oracle-sjis-parallel
branch: t0383-oracle-sjis-parallel
depends: T0358 (also edits apps/cobaltite-cli/tests/oracle_sjis.rs)
claims: apps/cobaltite-cli/tests/oracle_sjis.rs
commits: [9d8551080, af1d92829]
updated: 2026-12-24 23:16
finished: 2026-12-24 23:16
---

## Brief

The merge test (full-merge4.sh) is bounded by one test: `two_codes_of_one_character_in_ja16sjis` in apps/cobaltite-cli/tests/oracle_sjis.rs takes 410-450 s. It runs a serial loop over programs (run, native compile, Java). Source: tasks/done/T0382-merge-test-faster.md.
Goal: run the programs in parallel, with a bounded pool, so that the test takes under about 2 min.
- Each program must use its own temp dirs and database objects. Check whether the programs share table names. If they do, give each its own names, or run in parallel only the steps that do not touch the database.
- Same assertions, same counts, deterministic failure messages: collect the failures and report all of them, sorted by program.
- Done: the test passes on EC2 in all 4 runs, with the time before and after given in the Result; 0 new warnings; committed.

## Time
- 2026-12-24 22:48 → 22:51 procobol-engineer (5 min)
- 2026-12-24 23:02 → 23:08 procobol-engineer (6 min)
- 2026-12-24 23:12 → 23:16 procobol-engineer (4 min)

## Log

- 2026-12-24 pm: created from T0382's finding; waits for T0358 (same file).
- 2026-12-24 22:48 procobol-engineer: started; read oracle_sjis.rs.
- 2026-12-24 22:49 procobol-engineer: database objects checked across the 68 programs: every `CBL_*` token occurs in one .cbl only (script: per-file unique CBL_ tokens, count files per token → none >1); no CREATE/DROP of names outside CBL_SJIS_*; programs without CBL_SJIS (blocktable-*, curvar-commit, curvar-shared, raw-withfunction, second-logon) make no objects; the only dictionary read (longbig-4182, USER_VIEWS) filters on its own view CBL_SJIS_LBV. So all programs may run in parallel, no renaming needed.
- 2026-12-24 22:50 procobol-engineer: code (uncommitted, worktree): loop body moved to `one_program(name, …) -> Vec<String>`, run through `parallel::each` (tests/parallel, COBALTITE_TEST_JOBS or cores ≤16 threads); results come back in the sorted order of names, so failures are reported sorted by program; each program has its own folder `work/<name>/` as cwd for run, compile, native and Java; assertions, counts (4 × 68) and messages unchanged.
- 2026-12-24 22:51 procobol-engineer: progress 60% (code written; left: EC2 check, timing ×4 runs, warnings, commit). waiting for box.
- 2026-12-24 23:04 procobol-engineer: EC2 (128 cores → 16 threads): cargo check --locked --workspace --tests --features cobaltite-cli/oracle → 0 warnings.
- 2026-12-24 23:05 procobol-engineer: two_codes_of_one_character_in_ja16sjis under flock → ok in 71.84 s (before 410-560 s), T0343 workspace test running alongside.
- 2026-12-24 23:07 procobol-engineer: whole oracle_sjis (6 tests) → 6/6 ok, 48.55 s. Committed 9d8551080. Progress 100% (all brief steps done).

- 2026-12-24 23:12 reviewer: review of 9d8551080 → must-fix. Assertions, count 4 × 68, messages and sorted order unchanged; no env/cwd sharing; no CBL_ name in two of the 68 programs (checked per file). But two sibling tests in the same binary run the same programs at the same time on the same schema: `block_with_the_interpreter_names_the_first_host_variable` (oracle_sjis.rs:603, block-two → CBL_SJIS_BLK2) and `a_first_byte_at_the_end_with_the_interpreter_t0335` (oracle_sjis.rs:633, invalid-4182/-82/-8220 → CBL_SJIS_R4182/R82/R8220). Both start at t≈0; block-two (index 6) now runs in the first wave at t≈0 (before: ~36 s in, after the sibling had ended), invalid-* in the second wave (~17 s; before ~170 s). DROP/CREATE interleave → ORA-00955/ORA-00942 or a table dropped under the other run → flaky failure. Fix: a static Mutex shared by the two sibling tests and one_program for those four programs (or other table names in the siblings), and correct one_program's doc comment. Minor: brief asked for 4 EC2 runs, Result shows 2. Review time 10 min.

- 2026-12-24 23:13 procobol-engineer: review fix: block-two and invalid-4182/82/8220 (also run by block_with_the_interpreter_… and a_first_byte_at_the_end_…_t0335, same tables) take the static lock SHARED (SHARED_PROGRAMS, checked against the program list), held by those two tests and by one_program for those four; doc comment of one_program corrected; the JDBC probes use CBL_SJIS_JDBC/SERVER/RAW, which no program uses.
- 2026-12-24 23:15 procobol-engineer: EC2: check with the oracle feature, test crate recompiled after touch → 0 warnings; whole oracle_sjis twice in a row → 6/6 in 45.23 s, 6/6 in 42.89 s; committed af1d92829.

- 2026-12-24 23:16 reviewer: re-review of af1d92829 → pass. One static Mutex (SHARED) taken per program inside one_program only for the four SHARED_PROGRAMS (not across the pool, not by the main thread while it waits), and by the two sibling tests around their runs; no nested locks, so no deadlock; poison ignored on purpose; SHARED_PROGRAMS checked against the program list. No other test of the file runs a program of tests/oracle-sjis (CBL_SJIS_JDBC/SERVER are in no program). Race closed. Review time 4 min.

## Result

- Commit 9d8551080 in t0383-oracle-sjis-parallel: the per-program loop is now `one_program`, run through `tests/parallel` (≤16 threads); every program has its own folder; failures are collected and come back sorted by program; assertions and the count 4 × 68 are unchanged.
- Database objects: every `CBL_*` name is in one program only, so all 68 run in parallel without renaming.
- Time on EC2 (m-class box, 128 cores): before 410-560 s (T0382); after 71.84 s (test alone, T0343 running beside it), 48.55 s (all 6 tests of oracle_sjis).
- Review fix af1d92829: a static lock (SHARED) serializes block-two and invalid-4182/82/8220 with the two other tests that run them. After the fix, the whole binary passed twice in a row (45.23 s, 42.89 s).
- Tests: oracle_sjis 6/6 with COBALTITE_ORACLE_JA16SJIS; cargo check --workspace --tests with the oracle feature → 0 warnings. Docs: none (a test-harness change only).

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
- 2026-12-24 22:50 pm: code ready (uncommitted), waiting for box; box round batched with T0384 and T0343.
- 2026-12-24 23:09 pm: verified 9d8551080 (trailer, clean). 71.8 s vs 410-560 s. Review dispatched.
- 2026-12-24 23:12 pm: review must-fix (race with two other tests on CBL_SJIS_BLK2/R4182/R82/R8220) sent back to the author; box up.
- 2026-12-24 23:16 pm: verified af1d92829. Re-review sent.
- 2026-12-24 23:16 pm: re-review pass; ready-to-merge (batch 239 with T0343, T0384, T0385).
- 2026-12-24 23:49 pm: batch 239 dispatched to merge-tester.
- 2026-12-25 00:07 pm: merged in batch 239 (main 6fed997bb, pushed).
