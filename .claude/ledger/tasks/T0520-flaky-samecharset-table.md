---
id: T0520
title: "One-off: samecharset-table-interpreter (compiled) ran instead of being refused"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 75
state: running
worktree: ../koopa-rs-t0520-flaky-samecharset
branch: t0520-flaky-samecharset
depends: T0455
claims: tests/oracle-refused (samecharset-table-interpreter), crates/cobaltite-description/src/sql (interpreter charset checks)
---

## Brief

In one full tools/oracle-test.sh run on the task slot (T0500 branch 3a66fa704, 2026-12-25 about 13:20), the oracle-refused program `samecharset-table-interpreter`, compiled, was not refused ("the Oracle client gave a text which is not UTF-8") and ran to exit 0, failing `refused_with_the_database`. Rerun 1/1 on main 633b12815 and on the branch, and cli oracle 18/18: not reproduced. A refusal that sometimes does not happen is a wrong-result defect. Find the source of non-determinism (environment such as NLS_LANG leaking between tests, test order, a cached build of the compiled program, a container state, hash-map order in the charset check). T0455 changes this charset area, so start after it merges. Details: tasks/T0500-ansi-dynamic-length-byte-order.md (Log).

Done: cause found and fixed with a test that would fail on the old behaviour, or, if it cannot be reproduced after a stress loop (e.g. 20 runs of that test and of the whole cli oracle suite), report the loop counts and close as not reproduced.

## Time

- 2026-12-25 14:48 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0500 report.
- 2026-12-25 15:00 procobol-engineer: cause found by reading: refused_with_the_database holds no COBALTITE_PROGRAM_TABLES lock and runs at the same time as with_the_database_and_with_the_answers / in_java_with_the_database; programs_which_share_objects groups only within one folder; samecharset-table-interpreter (oracle-refused) and samecharset-table (oracle) both DROP/CREATE/DROP CBL_TBYTES. If the other drops (or recreates empty) between INSERT and the SELECT of the block, the SELECT gets an error or no row, no non-UTF-8 text reaches the interpreter, the program displays SQLCODE and ends with exit 0. Only overlap of CBL_ names between the folders (scan of all oracle-refused vs tests/oracle + oracle.rs). Fix: own table CBL_TBYTESI + DB-less guard test refused_programs_share_no_object_with_the_others.
- 2026-12-25 15:25 procobol-engineer: committed ada8781b7: CBL_TBYTESI in samecharset-table-interpreter.cbl; oracle.rs: objects_named + program_text helpers, guard test refused_programs_share_no_object_with_the_others (no database); programs_which_share_objects now reads Shift_JIS programs lossily (read_to_string failed on nls.cbl, so its objects were never grouped; today no other program shares CBL_NLS, no change of groups). Outside the claim: apps/cobaltite-cli/tests/oracle.rs (small additive edit near programs_which_share_objects). EC2: guard test with the old table name FAILED ("samecharset-table-interpreter.cbl names CBL_TBYTES"), with the new 1/1 ok; cargo check -p cobaltite-cli --features oracle --tests 0 warnings.

## Result

## Notes for others
- 2026-12-25 14:46 pm: dispatched (main dc4fe1c8c, user approved box round 14:47).
