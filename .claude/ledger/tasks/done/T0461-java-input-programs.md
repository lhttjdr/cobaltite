---
id: T0461
title: "Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH"
owner: java-engineer
priority: medium
size: L
estimate_h: 3
actual_min: 121
progress: 100
state: merged
worktree: ../koopa-rs-t0461-java-input
branch: t0461-java-input
depends: 
claims: crates/cobaltite-java (not CobolSql/Jdbc/CobolDatabase), apps/cobaltite-cli/tests/nist.rs, apps/cobaltite-cli/tests/nist/communication/NC214M.toml, docs/translation/java.md, docs/todo.md, docs/dialects/compatibility (Java section)
07ec10f57 5798c5512 6b7f1b51a 86783bd58 92b455f14
---

## Brief

From docs/todo.md (item group 12 in tasks/T0451-todo-cleanup.md Result). Java: --input programs (CM, DB205A), description read without EXEC SQL, STOP literal in separate translation, NC214M, EXTFH. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 20:00 → 20:46 java-engineer (46 min)
- 2026-12-25 20:52 → 21:01 java-engineer (9 min, review fix)
- 2026-12-25 21:40 → 22:46 java-engineer (66 min, Oracle -1012 investigation)
- 2026-12-25 20:47 → 20:52 reviewer (5 min, review)
- 2026-12-25 21:02 → 21:06 reviewer (4 min, re-review)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 20:00 java-engineer: started in koopa-rs-t0461-java-input (main 88b4df16d); reading todo entry and Java runtime.
- 2026-12-25 20:20 java-engineer: items 2+3 (description read in every run, STOP/files of separately translated programs): main always calls CobolDescription.describe(); Cobol.describe() reads lazily (reflection) for runs without a translated main; CALL not given (literal and item) ends with the interpreter message whenever a description is given; with a description the clock ends the run as interp without `now`. Tests: new description_without_sql_files_or_stop_docs_using_input (files_and_calls), Driver cases in stop_with_a_literal (programs); adjusted gnucobol/hexadecimal minimal-runtime asserts (runtime now always has the SQL set). First EC2 run: check 0 warnings, 6 binaries, 1 failure what_it_looks_like (expected text; fixed).
- 2026-12-25 20:20 java-engineer: nist.rs: described programs (CM*, DB205A) now run in Java with COBALTITE_INPUT instead of "not tried".
- 2026-12-25 20:29 java-engineer: run3: check 0 warnings; cobaltite-java all 25 binaries passed. NIST sample CM101M,DB205A,NC214M,OBNC1M Java: GC/ISO 4 programs, 2 refused (CM101M, DB205A: "the communication module" at translation), 2 same, 0 different; IBM 2/2 same.
- 2026-12-25 20:29 java-engineer: added `now` of the description in Java (stopped moment, "computer"; `tick` still refused) with interp cross-check cases (8 asks x 5 descriptions); NC214M gets a description with a stopped now and nist.rs no longer masks its time digits.
- 2026-12-25 20:40 java-engineer: run4-6 on the final tree: `cargo check --locked --workspace --tests` 0 warnings; cobaltite-java 25/25 binaries ok (files_and_calls 23, programs 34, sql 230, ...); NIST Java sample as above with NC214M "same" unmasked; NIST compiled NC214M: 1 compiled per dialect, 5/5 tests ok. Reflection failure in Cobol.describe made an internal error (unreachable: every class with a main ships CobolDescription).
- 2026-12-25 20:45 java-engineer: commits 07ec10f57 (description in every run, CALL, now), 5798c5512 (NIST --input), 6b7f1b51a (NC214M); each checked with git show --stat. EC2 target/tmp removed, ec2.md line removed (box left to the PM).

- 2026-12-25 20:51 reviewer: verdict MUST-FIX (2). (1) Cobol.java describe() (lines ~205-221, called from describedFile/pause/time): a run without a translated main (separately translated program started by Java code) reads the description only at its first STOP literal, file open or date/time use. A refused key (`accept`, `arguments`, `switches`, `keys`, ...) is refused after the program has run and printed (programs.rs stop_with_a_literal Driver case pins out "a\n" before the refusal), and a program that never reaches those places ignores the description entirely (e.g. ACCEPT FROM ARGUMENT-VALUE with `arguments` given: run uses the description, Java the real arguments, no refusal), the original todo defect for this run shape. Fix: call Cobol.describe() at the entry of each program before its first statement; test the Driver refusal with empty stdout. (2) Cobol.fullYear (YEAR-TO-YYYY, DAY-TO-YYYYDDD, DATE-TO-YYYYMMDD with the year defaulted) now follows `now` and ends without it, but no case of description_without_sql_files_or_stop_docs_using_input asks for it; add e.g. `COMPUTE N = FUNCTION YEAR-TO-YYYY(24)` to `asking`. Checked OK: main describes before running (procedures.rs); CALL literal/item with a description gives the given.rs message, also with ON EXCEPTION (cross-checked); `now` parsing equals cobaltite-description time() (offset required, leap second, hundredths); 8x5 cross-check cases; tick refused; NIST --input via COBALTITE_INPUT; NC214M.toml; java.md and compatibility row agree en/zh/ja, CJK spacing fine; todo removals are done items. Minor: docs/todo.md:505 EXTFH still names T0461 (now T0572); the rewritten --input todo item has no task id. Doubt only: CALL by item naming an Oracle/MQ routine with a description now says "there is no program" where run handles the routine (Java differed already without a description).

- 2026-12-25 21:01 java-engineer: review fix 86783bd58: run() of each outermost program calls Cobol.describe() before its first statement; Driver refusal now with empty stdout; `arguments` description refused before anything (Driver and main); ACCEPT FROM ARGUMENT-VALUE pinned as refused at translation ("not supported in Java: ACCEPT X FROM ARGUMENT-VALUE"); YEAR-TO-YYYY added to the now cross-check; todo EXTFH -> T0572, --input item -> T0461. EC2: check 0 warnings; cobaltite-java 25/25 binaries (programs 34/34 after fixing one assertion text); NIST Java sample NC214M,OBNC1M,NC101A,SQ101M,IX101A 5/5 same in GC/IBM/ISO; target/tmp removed.

- 2026-12-25 21:05 reviewer: re-review of 86783bd58: PASS. (1) procedures.rs:556-560 run() of every outermost program calls Cobol.describe() after local-storage setup and before the first statement (no-op once main read it); programs.rs stop_with_a_literal now pins empty stdout for the Driver `accept` refusal and an `arguments` description refused with empty stdout via Driver and main; ACCEPT FROM ARGUMENT-VALUE refusal at translation pinned. (2) YEAR-TO-YYYY(24) added to the `now` cross-check. todo ids fixed (EXTFH T0572). Remark, not blocking: the --input todo item (todo.md:477) now names T0461, which goes to done; the open gap there (no communication module in Java) would better name an open task or none. Not checked: an ENTRY point or OO method started directly by Java code does not go through run() (edge, no claim in docs).

- 2026-12-25 22:46 java-engineer: batch 271b Oracle -1012: merged origin/main (45294fdc8) into the branch (merge 92b455f14, no conflicts). Not reproduced: `COBALTITE_ORACLE_KEEP=1 tools/oracle-test.sh` in the task slot 4 times in a row on the merged tree, all green (description 74/74, cli oracle 35/35 each; run 4 while the box had load average ~100 from the merge test). All listed failing tests run only `cobaltite run` / lint (ODPI-C, user COBALTITE); T0461 changes no code they reach (only crates/cobaltite-java, nist.rs, docs; the cli uses cobaltite-java only for `java`/`test`). -1012 after CONNECT means the CONNECT itself failed (its SQLCODE is not shown by those programs); suspects outside T0461: merge-slot database load or login delay after host_length_with_the_database's deliberate wrong password (Oracle 23 delays logins after failed attempts). The failing run logs (/tmp/fm4) were overwritten, so the ORA code of the failed CONNECT is unknown. Merged tree: check 0 warnings, cobaltite-java all binaries ok.

## Result

Done (3 of the 5 items fully, 1 as refusal; EXTFH open):
- Description read without EXEC SQL: main of every program reads it (`CobolDescription.describe`), refusing the keys Java does not take before anything runs; CALL of a program not given (literal or item) then ends the run with the interpreter's message, also with ON EXCEPTION; the date/time follow `now` (stopped or "computer"; without `now` the interpreter's error); `tick` refused. Cost: the runtime of every program with a main now ships CobolDescription, CobolSql, CobolDatabase, Unspecified, HexFloat, Functions (java.md updated; gnucobol/hexadecimal tests now check the classes' own `uses_*`).
- STOP literal in separate translation: a program started without a translated main reads the description lazily (`Cobol.describe`, reflection) at its first STOP/file/time use; tested with a Java Driver class.
- --input programs: NIST Java runs them with COBALTITE_INPUT; CM programs and DB205A are refused at translation (communication module), no longer "not tried".
- NC214M: description with stopped `now`; report compared whole in Java; interpreter and compiled rows unchanged.
- Docs: java.md en/zh/ja, compatibility Java row en/zh/ja, todo.md (two items removed, --input item rewritten, NC214M removed).

Open:
- EXTFH: not done. Needs research whether JVM COBOL reads extfh.cfg (local reference has no page on it; VC 2.3U2 env-var page GUID-F0C24B4E only names EXTFH and COBCONFIGJVM). Then either the reading in Java or a refusal at start when a configuration file is there; note the existing narrower refusal in CobolFile (HRFLRHEXFH29 test in micro_focus.rs) would then change. todo.md entry kept.
- Not run: full NIST Java/compiled (only samples), golden (no grammar change).

## Notes for others
- 2026-12-25 pm note (from T0480): the Java test harness parses without a dialect (crates/cobaltite-java/tests/common/mod.rs:137); GC E(C+1) cross-check is listed not-yet there. Consider passing the dialect.
- 2026-12-25 19:59 pm: dispatched from main 88b4df16d (user 19:55: adjust parallelism to load; EC2 433 GB free, local 3 GB free).
- 2026-12-25 20:46 java-engineer: for T0551/T0541 (CobolSql/CobolDescription area): CobolDescription.java got `describe()`, `stoppedAt()`, Description.now/nowOfComputer and a `now` case in `entry`; "now" left NOT_OF_SQL. Merge conflicts there should keep both.
- 2026-12-25 20:47 pm: 07ec10f57 5798c5512 6b7f1b51a verified; review dispatched. EXTFH item split to T0572 (research first).
- 2026-12-25 20:51 pm: review must-fix (describe() at program entry; fullYear test; todo ids) sent back to author.
- 2026-12-25 21:02 pm: 86783bd58 verified; re-review sent to a123908cc0cc2e6d1. Java CALL-by-item of Oracle/MQ routines (pre-existing) noted to T0563.
- 2026-12-25 21:02 pm: re-review PASS; ready-to-merge at 86783bd58. Open bits -> T0573.
- 2026-12-25 22:03 pm: left out of batch 271b: with T0461 the cli oracle suite failed (2 then 11 tests) with SQLCODE -1012 instead of the expected output/refusal; intermittent; green without it. Sent back.
- 2026-12-25 22:47 pm: -1012 not reproducible in 4 task-slot runs (one under merge load); failing tests do not reach T0461 code. Back to ready-to-merge at 92b455f14 (batch 273); merge-tester keeps oracle.log if it fails again. Diagnosis of the flaky -1012 → T0582.
- 2026-12-25 23:45 pm: merged in batch 273 (main 91307ac59).
