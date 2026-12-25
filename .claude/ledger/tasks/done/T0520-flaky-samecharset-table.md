---
id: T0520
title: "One-off: samecharset-table-interpreter (compiled) ran instead of being refused"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 36
progress: 100
state: merged
updated: 2026-12-25 15:24
commits: ada8781b7
worktree: ../koopa-rs-t0520-flaky-samecharset
branch: t0520-flaky-samecharset
depends: T0455
claims: tests/oracle-refused (samecharset-table-interpreter), crates/cobaltite-description/src/sql (interpreter charset checks)
---

## Brief

In one full tools/oracle-test.sh run on the task slot (T0500 branch 3a66fa704, 2026-12-25 about 13:20), the oracle-refused program `samecharset-table-interpreter`, compiled, was not refused ("the Oracle client gave a text which is not UTF-8") and ran to exit 0, failing `refused_with_the_database`. Rerun 1/1 on main 633b12815 and on the branch, and cli oracle 18/18: not reproduced. A refusal that sometimes does not happen is a wrong-result defect. Find the source of non-determinism (environment such as NLS_LANG leaking between tests, test order, a cached build of the compiled program, a container state, hash-map order in the charset check). T0455 changes this charset area, so start after it merges. Details: tasks/T0500-ansi-dynamic-length-byte-order.md (Log).

Done: cause found and fixed with a test that would fail on the old behaviour, or, if it cannot be reproduced after a stress loop (e.g. 20 runs of that test and of the whole cli oracle suite), report the loop counts and close as not reproduced.

## Time

- 2026-12-25 14:48 → 15:24 (36 min) procobol-engineer

## Log

- 2026-12-25 pm: created from T0500 report.
- 2026-12-25 14:58 procobol-engineer: cause found by reading: refused_with_the_database holds no COBALTITE_PROGRAM_TABLES lock and runs at the same time as with_the_database_and_with_the_answers / in_java_with_the_database; programs_which_share_objects groups only within one folder; samecharset-table-interpreter (oracle-refused) and samecharset-table (oracle) both DROP/CREATE/DROP CBL_TBYTES. If the other drops (or recreates empty) between INSERT and the SELECT of the block, the SELECT gets an error or no row, no non-UTF-8 text reaches the interpreter, the program displays SQLCODE and ends with exit 0. Only overlap of CBL_ names between the folders (scan of all oracle-refused vs tests/oracle + oracle.rs). Fix: own table CBL_TBYTESI + DB-less guard test refused_programs_share_no_object_with_the_others.
- 2026-12-25 15:05 procobol-engineer: committed ada8781b7: CBL_TBYTESI in samecharset-table-interpreter.cbl; oracle.rs: objects_named + program_text helpers, guard test refused_programs_share_no_object_with_the_others (no database); programs_which_share_objects now reads Shift_JIS programs lossily (read_to_string failed on nls.cbl, so its objects were never grouped; today no other program shares CBL_NLS, no change of groups). Outside the claim: apps/cobaltite-cli/tests/oracle.rs (small additive edit near programs_which_share_objects). EC2: guard test with the old table name FAILED ("samecharset-table-interpreter.cbl names CBL_TBYTES"), with the new 1/1 ok; cargo check -p cobaltite-cli --features oracle --tests 0 warnings.
- 2026-12-25 15:22 procobol-engineer: tools/oracle-test.sh --no-fail-fast (task slot, COBALTITE_ORACLE_KEEP=1): description 66 + mq 13, cli oracle 20/20 (incl. refused_with_the_database and the new guard), oracle_sjis 8/8 but skipped inside (no JA16SJIS connect string; change does not touch it). target/tmp removed.
- 2026-12-25 15:15 procobol-engineer: race reproduced on EC2 (task slot, kept container): scratch loop runs samecharset-table (tests/oracle) repeatedly with `run` while samecharset-table-interpreter runs N times with the interpreter. Old table name CBL_TBYTES: 1 of 1 (killed by set -e after), 0 of 20, 7 of 60 ran to exit 0 (output SQLCODE -942 after the INSERT, -6550 for the block, then 0: table dropped by the other program), the rest refused. New CBL_TBYTESI: 20/20 and 60/60 refused, 0 ran. Cause confirmed. Script kept outside the repo (scratchpad, not committed).

## Result

- Cause: a race between tests, not the interpreter. refused_with_the_database holds no COBALTITE_PROGRAM_TABLES lock and runs at the same time as with_the_database_and_with_the_answers and in_java_with_the_database; programs_which_share_objects groups only within one folder. samecharset-table-interpreter (oracle-refused) and samecharset-table (oracle) both used CBL_TBYTES; when the other dropped it between INSERT and the SELECT of the block, the SELECT failed (-942/-6550), no non-UTF-8 text reached the interpreter, and the program ended with exit 0. The charset check itself is deterministic.
- Fix (ada8781b7, branch t0520-flaky-samecharset): own table CBL_TBYTESI; guard test refused_programs_share_no_object_with_the_others (no database) fails when a refused program names a CBL_ object of tests/oracle or oracle.rs (failed on the old name, passes now); programs_which_share_objects reads Shift_JIS programs too (it ignored nls.cbl; no change of groups today).
- Reproduced: scratch loop with samecharset-table running beside it: old name 7/60 (+1/1) ran to exit 0; new name 0/80.
- Tests: guard 1/1; check -p cobaltite-cli --features oracle --tests 0 warnings; oracle-test.sh: description 66, mq 13, cli oracle 20/20, oracle_sjis skipped inside.
- Docs: none (test-infrastructure fix; no behaviour or support change).
- Outside the claim: apps/cobaltite-cli/tests/oracle.rs (additive, near programs_which_share_objects); may touch merge with T0516/T0517/T0519 if they edit oracle.rs.

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
- 2026-12-25 15:23 pm: ada8781b7 verified (race between tests on shared table CBL_TBYTES; 7/60 reproduced, 0/80 after); review dispatched. Touches apps/cobaltite-cli/tests/oracle.rs (possible text conflict with RAW branch).
- 2026-12-25 15:24 pm: review PASS (afe59194849da8e1a). Doubts: guard sees only CBL_ names (could also check refused programs create only CBL_ objects); lossy SJIS edge. Possible text conflict with RAW branch in oracle.rs ~90. ready-to-merge.
- 2026-12-25 16:01 pm: merged in batch 263 (main 7810f2180).
