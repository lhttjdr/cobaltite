---
id: T0479
title: "Java: an ASSIGN file the description does not place is opened by name (run/compiled refuse); Java refuses a description with [files]"
owner: java-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 12
progress: 70
state: waiting-for-box
updated: 2026-12-25 10:59
worktree: ../koopa-rs-t0479-java-assign-unplaced
branch: t0479-java-assign-unplaced
depends:
claims: crates/cobaltite-java (file open, description [files]), its tests
commits:
---

## Brief

Found by T0447 (tasks/T0447-cobsql-cstop.md, Notes for others): run and compiled refuse an ASSIGN file that the description does not place; Java opens it by its name instead, and refuses a description that has [files]. Java must do what run does or refuse before running: make Java refuse the unplaced file as run does (same message), and implement or refuse-before-running the [files] case consistently. Cross-check tests; docs en/zh/ja (translation/java.md).

## Time

- 2026-12-25 10:47 → 10:59 java-engineer (12 min)
- 2026-12-25 11:10 → (open) java-engineer

## Log

- 2026-12-25 10:16 pm: created from T0447's notes.
- 2026-12-25 10:50 java-engineer: run's rule is `Description::file` (cobaltite-description lib.rs:774): exact name, then ASCII other case, else refusal "the description of the input does not tell where the file X is" unless other-files; the interpreter asks it first in `located` (before 38/41 and devices), also for the message of a failed operation. Java read the description only for EXEC SQL/STOP and refused `files`.
- 2026-12-25 10:57 java-engineer: implemented (uncommitted, box down): CobolDescription takes `files` (paths from the description's folder, TreeMap as the BTreeMap) and `other-files` (flag); Cobol.describedFile mirrors `Description::file`; CobolFile.opening finds it first, place() uses it (no mapping/devices/COBDATA), isNameless/path skip; main of programs with files (has_files) reads the description before the program starts (so CobolDescription etc. are in the runtime of every file program, as for STOP). Test `files_which_the_description_places_docs_using_input` (files_and_calls.rs, interp vs Java, 6 cases: placed MF/default, not placed after output, other-files, no files at first OPEN, `files.CUSTIN = 5` refused before running). oracle.rs CSTOP test: Java now gets the same description with [files]; comment fixed. Docs: translation/java.md en/zh/ja, compatibility Java table row en/zh/ja, todo.md T0461 items (separately translated programs still open by name).
- 2026-12-25 10:59 java-engineer: box stopped; not compiled or tested. Waiting for box.

## Result

Code and docs done in the worktree, uncommitted (not compiled: box down). To do on the box: `cargo check --locked --workspace --tests`; `cargo test --locked -p cobaltite-java --test files_and_calls --test programs --test descriptions --test sql --test messages_in_source_encoding --no-fail-fast`; `-p cobaltite-cli --test oracle cstop` with Oracle (ignored test, tools/oracle-test.sh); `-p cobaltite-rules --test docs_contents`. Then commit.

## Notes for others
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:59 java-engineer: every program translated to Java with files now ships CobolSql/CobolDescription/CobolDatabase/Unspecified/HexFloat/Functions in `cobaltite java` output (needed to read the description); T0461 (main reads the description always) would make this uniform.
- 2026-12-25 11:00 pm: code written uncommitted, waiting for box. Separately translated programs still open by name -> T0461 (todo.md).
