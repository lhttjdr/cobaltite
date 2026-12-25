---
id: T0454
title: "Pro*COBOL todo 44: decode_shown (Rust) vs decode (Java) shown text kept equal"
owner: java-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 17
progress: 100
state: review
worktree: ../koopa-rs-t0454-decode-shown-java
branch: t0454-decode-shown-java
depends: 
updated: 2026-12-25 09:55
commits: [7ad8b63eb]
finished: 2026-12-25 09:55
claims:
  - crates/cobaltite-description/src/sql.rs
  - crates/cobaltite-java/src/CobolSql.java
  - apps/cobaltite-cli/tests/oracle_sjis.rs
  - apps/cobaltite-cli/tests/oracle-sjis/lobwrite-4182.*
  - docs/todo.md
  - docs/{,zh/,ja/}using/input/sqlca.md
---

## Brief

From docs/todo.md (item group 3 in tasks/T0451-todo-cleanup.md Result). Pro*COBOL todo 44: decode_shown (Rust) vs decode (Java) shown text kept equal. Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time
- 2026-12-25 09:38 → 09:55 java-engineer (17 min)

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).
- 2026-12-25 09:44 java-engineer: started (09:38). Todo item is no. 43 in docs/todo.md (decode_shown vs decode). Finding: Rust sent_text (exact) used decode_shown always, Java sentChars uses decode where it succeeds and shown (=decode_shown) only where decode refuses; observable in the AMOUNT of LOB WRITE into a CLOB (units = characters). Fix: Rust sent_text takes decode first (Oracle reads X'4182' as A, measured oracle_sjis.rs:475, T0335), decode_shown only where decode refuses. New cross-check program tests/oracle-sjis/lobwrite-4182 (run, compiled, Java; AMOUNT 1 writes A, AMOUNT 2 refused 13-17); docs sqlca.md en/zh/ja; todo item removed. progress 60 (code+docs written; box tests left).

- 2026-12-25 09:50 java-engineer: first box run: check 0 warnings, description lib sql 31/31, oracle_sjis 6/7: lobwrite-4182 in Java refused at the first WRITE (X'4182' changed: driver takes a CLOB as characters, CobolSql chars/changedAt), run and compiled passed. Added lobwrite-4182.java.out with that refusal; docs and comments corrected (Java refuses the WRITE, reads the buffer alike).
- 2026-12-25 09:55 java-engineer: rerun green: oracle_sjis 7/7 (276 runs), check --workspace --tests 0 warnings, manual_pages 3/3. Committed 7ad8b63eb. progress 100 (brief steps done).

## Result
Committed 7ad8b63eb on t0454-decode-shown-java. Rust `sent_text` (sql.rs) now uses `decode` where it reads the bytes and `decode_shown` only where it refuses them, as Java `sentChars` does; X'4182' of JA16SJIS is A in both (Oracle reads it so, oracle_sjis.rs:475, T0335). Observable in the AMOUNT of LOB WRITE into a CLOB (units = characters, 13-17): new tests/oracle-sjis/lobwrite-4182 (run and compiled: AMOUNT 1 writes X'41', AMOUNT 2 refused "the buffer has 1 units, less than the amount 2"); Java refuses that WRITE earlier (lobwrite-4182.java.out: the driver takes a CLOB only as characters, so X'4182' would not go as it is), so the program exercises the shown text in Rust only; the Java side of the cross-check is its refusal and the log up to it. No other place shows the difference: binds are logged and sent as bytes; Seen.values has no Java counterpart. Docs: sqlca.md en/zh/ja (new bullet), todo item 43 removed (the brief's "todo 44" is numbered 43 in docs/todo.md). Tests: check --workspace --tests 0 warnings; description lib sql 31/31; cli --features oracle oracle_sjis 7/7 (JA16SJIS DB); manual_pages 3/3. Not run: cli tests/oracle (AL32UTF8; decode and decode_shown agree for UTF-8 where decode succeeds), java sql (Java change is a comment only). Compatibility README unchanged (no support cell changes).

## Notes for others
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 09:54 pm: 7ad8b63eb verified; review dispatched.
- 2026-12-25 09:57 pm: review passed (Java LOB WRITE refusal is a documented run-time refusal). Asked for a comment at lob/database.rs:285 and a Result correction; then ready-to-merge.
