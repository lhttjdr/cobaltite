---
id: T0479
title: "Java: an ASSIGN file the description does not place is opened by name (run/compiled refuse); Java refuses a description with [files]"
owner: java-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 30
progress: 100
state: merged
updated: 2026-12-25 11:27
worktree: ../koopa-rs-t0479-java-assign-unplaced
branch: t0479-java-assign-unplaced
depends:
claims: crates/cobaltite-java (file open, description [files]), its tests
commits: 6029a77d9 4033b342b
---

## Brief

Found by T0447 (tasks/T0447-cobsql-cstop.md, Notes for others): run and compiled refuse an ASSIGN file that the description does not place; Java opens it by its name instead, and refuses a description that has [files]. Java must do what run does or refuse before running: make Java refuse the unplaced file as run does (same message), and implement or refuse-before-running the [files] case consistently. Cross-check tests; docs en/zh/ja (translation/java.md).

## Time

- 2026-12-25 10:47 → 10:59 java-engineer (12 min)
- 2026-12-25 11:10 → 11:21 java-engineer (11 min)
- 2026-12-25 11:21 → 11:28 java-engineer (7 min)
- 2026-12-25 11:14 → 11:24 reviewer (10 min)

## Log

- 2026-12-25 10:16 pm: created from T0447's notes.
- 2026-12-25 10:50 java-engineer: run's rule is `Description::file` (cobaltite-description lib.rs:774): exact name, then ASCII other case, else refusal "the description of the input does not tell where the file X is" unless other-files; the interpreter asks it first in `located` (before 38/41 and devices), also for the message of a failed operation. Java read the description only for EXEC SQL/STOP and refused `files`.
- 2026-12-25 10:57 java-engineer: implemented (uncommitted, box down): CobolDescription takes `files` (paths from the description's folder, TreeMap as the BTreeMap) and `other-files` (flag); Cobol.describedFile mirrors `Description::file`; CobolFile.opening finds it first, place() uses it (no mapping/devices/COBDATA), isNameless/path skip; main of programs with files (has_files) reads the description before the program starts (so CobolDescription etc. are in the runtime of every file program, as for STOP). Test `files_which_the_description_places_docs_using_input` (files_and_calls.rs, interp vs Java, 6 cases: placed MF/default, not placed after output, other-files, no files at first OPEN, `files.CUSTIN = 5` refused before running). oracle.rs CSTOP test: Java now gets the same description with [files]; comment fixed. Docs: translation/java.md en/zh/ja, compatibility Java table row en/zh/ja, todo.md T0461 items (separately translated programs still open by name).
- 2026-12-25 10:59 java-engineer: box stopped; not compiled or tested. Waiting for box.
- 2026-12-25 11:20 java-engineer: box up. check clean; new test first failed (MF line sequential needs the platform in the interpreter) → switched the test files to ORGANIZATION SEQUENTIAL; then all green (see Result). Committed 6029a77d9.
- 2026-12-25 11:27 java-engineer: review items: test `placed_devices_and_unplaced_failures_docs_using_input` (READ of an unplaced never-opened file → refusal via place/placeOrName; placed ":CO" written to its path, MF), zh/ja rows link java.md#exec-sql. EC2: check --tests clean, files_and_calls 22/22. Committed 4033b342b.

- 2026-12-25 11:24 reviewer: reviewed 6029a77d9 read-only: pass. Java describedFile = Description::file (exact, then ASCII case, same message, folder-relative via resolveSibling = folder.join); OPEN asks it first as run's located (before 41/38/devices), SORT USING/GIVING go through opening too; place() refuses for failure messages as run's path(). SEQUENTIAL in the test is fair (placement precedes organization; MF LINE SEQUENTIAL without platform is refused in both). Minor: message-path refusal (unopened unplaced file) not driven by a test; device bypass for a placed file untested.

## Result

Committed 6029a77d9 in t0479-java-assign-unplaced. Java places files by the description as run does (`files`, `other-files`, same refusal message), main of file programs reads the description before running. EC2: check --workspace --tests 0 warnings; cobaltite-java files_and_calls 21/21, programs 34/34, descriptions 2/2, sql 186/186, messages_in_source_encoding 10/10; Oracle (task slot) cstop_abnormal_end_rolls_back 1/1 (both runs of oracle-test.sh); cobaltite-rules docs_contents 3/3. Open: programs translated apart still open files by name (todo.md, T0461).

## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:59 java-engineer: every program translated to Java with files now ships CobolSql/CobolDescription/CobolDatabase/Unspecified/HexFloat/Functions in `cobaltite java` output (needed to read the description); T0461 (main reads the description always) would make this uniform.
- 2026-12-25 11:00 pm: code written uncommitted, waiting for box. Separately translated programs still open by name -> T0461 (todo.md).
- 2026-12-25 11:22 pm: 6029a77d9 verified; review dispatched.
- 2026-12-25 11:25 pm: review (a1a156bc35dce45ad) passed; sent back 3 small items: test the failure-path refusal and the device bypass, zh/ja #exec-sql anchor.
- 2026-12-25 11:27 pm: 4033b342b verified (the 3 small review items: tests at the failure-path refusal and device bypass, anchors); PM-checked; ready-to-merge.
- 2026-12-25 11:41 pm: merged in batch 255 (main 62c1b2e6a).
