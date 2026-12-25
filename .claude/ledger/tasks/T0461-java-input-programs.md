---
id: T0461
title: "Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH"
owner: java-engineer
priority: medium
size: L
estimate_h: 3
actual_min: 0
progress: 35
state: running
worktree: ../koopa-rs-t0461-java-input
branch: t0461-java-input
depends: 
claims: crates/cobaltite-java (not CobolSql/Jdbc/CobolDatabase), apps/cobaltite-cli/tests/nist.rs, docs/translation/java.md, docs/todo.md, docs/dialects/compatibility (Java section)
---

## Brief

From docs/todo.md (item group 12 in tasks/T0451-todo-cleanup.md Result). Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 20:00 → (open) java-engineer

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

- 2026-12-25 20:00 java-engineer: started in koopa-rs-t0461-java-input (main 88b4df16d); reading todo entry and Java runtime.

- 2026-12-25 20:20 java-engineer: items 2+3 (description read in every run, STOP/files of separately translated programs): main always calls CobolDescription.describe(); Cobol.describe() reads lazily (reflection) for runs without a translated main; CALL not given (literal and item) ends with the interpreter message whenever a description is given; with a description the clock ends the run as interp without `now`. Tests: new description_without_sql_files_or_stop_docs_using_input (files_and_calls), Driver cases in stop_with_a_literal (programs); adjusted gnucobol/hexadecimal minimal-runtime asserts (runtime now always has the SQL set). First EC2 run: check 0 warnings, 6 binaries, 1 failure what_it_looks_like (expected text; fixed).
- 2026-12-25 20:20 java-engineer: nist.rs: described programs (CM*, DB205A) now run in Java with COBALTITE_INPUT instead of "not tried"; NIST sample CM101M,DB205A,NC214M,OBNC1M running.

## Result

## Notes for others
- 2026-12-25 pm note (from T0480): the Java test harness parses without a dialect (crates/cobaltite-java/tests/common/mod.rs:137); GC E(C+1) cross-check is listed not-yet there. Consider passing the dialect.
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
