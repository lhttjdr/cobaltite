---
id: T0383
title: "oracle_sjis: run the per-program loop of two_codes_of_one_character_in_ja16sjis in parallel"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0383-oracle-sjis-parallel
branch: t0383-oracle-sjis-parallel
depends: T0358 (also edits apps/cobaltite-cli/tests/oracle_sjis.rs)
claims: apps/cobaltite-cli/tests/oracle_sjis.rs
---

## Brief

The merge test (full-merge4.sh) is bounded by one test: `two_codes_of_one_character_in_ja16sjis` in apps/cobaltite-cli/tests/oracle_sjis.rs takes 410-450 s. It runs a serial loop over programs (run, native compile, Java). Source: tasks/done/T0382-merge-test-faster.md.
Goal: run the programs in parallel, with a bounded pool, so that the test takes under about 2 min.
- Each program must use its own temp dirs and database objects. Check whether the programs share table names. If they do, give each its own names, or run in parallel only the steps that do not touch the database.
- Same assertions, same counts, deterministic failure messages: collect the failures and report all of them, sorted by program.
- Done: the test passes on EC2 in all 4 runs, with the time before and after given in the Result; 0 new warnings; committed.

## Time

## Log

- 2026-12-24 pm: created from T0382's finding; waits for T0358 (same file).

## Result

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
