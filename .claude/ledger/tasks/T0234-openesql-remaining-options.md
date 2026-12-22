---
id: T0234
title: "OpenESQL remaining options: BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO (GEN-SQLCA split to T0237)"
owner: procobol-engineer
priority: medium
size: L
estimate_h: 3.6
actual_min: 15
progress: 80
started: 2026-12-23 01:08
state: review
worktree: ../koopa-rs-t0234-openesql-remaining
branch: t0234-openesql-remaining
depends: [T0229, T0231]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL part), crates/cobaltite-semantics (generated SQLCA)]
evidence: T0200 audit items #40 #47 #49 #51 #59; search records in docs/evidence.md (T0229)
updated: 2026-12-23 01:23
---

## Brief

Split from T0229 (its author sized the rest at 4–5 h). Implement or refuse with page IDs: GEN-SQLCA (generated SQLCA in the data division: a semantics change), BEHAVIOR=UNOPTIMIZED, AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO. Split further before dispatch if more than one area. Start after T0229 is merged.

## Time
- 2026-12-23 01:08 → 01:23 procobol-engineer (15 min)

## Log

- 2026-12-22 pm: created from T0229 Open.
- 2026-12-23 01:08 procobol-engineer: started; read README, T0229 Result, T0200 rows #40 #47 #49 #51 #59.

- 2026-12-23 01:12 procobol-engineer: pages read (ED 11.0 ja HRDBRHSQLO06, HRDBRHSQLO0K, HRDBRHSQLO08, HRDBRHSQLO05, HRDBRHESQL0Y, GUID-89019343, GUID-A6D23CA1, GUID-773F494B; ED 7.0 en GUID-F3AFCCF2; ED 2.3 ja GUID-643BE97C, GUID-F83D3B45). Plan:
  - (A) BEHAVIOR=UNOPTIMIZED accepted: OpenEsqlOptions.unoptimized; CLOSE_ON_COMMIT/ROLLBACK ignored, cursors stay open after COMMIT/ROLLBACK (GUID-A6D23CA1, GUID-773F494B); cursors not explicitly read only scroll (HRDBRHSQLO08, GUID-643BE97C); explicit FOR READ ONLY: whether it scrolls not stated -> scroll FETCH refused; primitives after UNOPTIMIZED refused (no column in the HRDBRHSQLO08 tables); ANSI92ENTRY with UNOPTIMIZED refused (conflicting close rules); SET SCROLLOPTION / SET CURSORTYPE refused under UNOPTIMIZED (HRDBRHESQL0Y: they take effect only then and change at run time whether later cursors scroll, which the IR fixes at DECLARE).
  - (B) AUTOCOMMIT, TRANSACTION=AUTO, ESQLVERSION=2.0 (= AUTOCOMMIT + CURSORCASE; its SET CONCURRENCY/SCROLLOPTION defaults matter only under UNOPTIMIZED, where KEYSET also scrolls) accepted; SET AUTOCOMMIT ON/OFF and BEGIN TRAN tracked per database in the description session (Rust sql.rs + Java CobolSql.java); in autocommit mode outside BEGIN TRAN each statement commits, and whether that closes the open cursors no page tells -> open cursors are marked (ended_by) so a FETCH needs its own answer, as after COMMIT today. SET AUTOCOMMIT ON then executes too (IR refusal removed).
  - (C) GEN-SQLCA: separable (semantics names like hirdb.rs + IR area like hirdb_area + Java), overlaps T0159 semantics files; proposed as its own task, refusal kept. Order: A, B, docs, then hand over.
- 2026-12-23 01:16 procobol-engineer: code written (uncompiled): options.rs (unoptimized/autocommit/transaction_auto, SqlOption::Unoptimized/Autocommit/TransactionAuto, ESQLVERSION=2.0 = AUTOCOMMIT+CURSORCASE, primitives after UNOPTIMIZED and ANSI92ENTRY+UNOPTIMIZED refused), ir/sql.rs (SET AUTOCOMMIT ON executes; SET SCROLLOPTION refused under UNOPTIMIZED), description sql.rs + Java CobolSql.java (UNOPTIMIZED keeps cursors open; autocommit state per database, BEGIN TRAN, marking open cursors). A [database] with connect is already refused for OpenESQL (to_database.rs:19), so no extra check. Progress 45% (code of A and B; tests, docs left).
- 2026-12-23 01:23 procobol-engineer: tests written in crates/cobaltite-interp/tests/sql/cases.rs (new behavior_unoptimized_guid_643be97c_a6d23ca1_773f494b, autocommit_hrdbrhsqlo06_guid_89019343_hrdbrhsqlo0k; old refusals removed from behavior_of_open_esql, sql_directive_of_micro_focus, other_options_of_open_esql and the SET AUTOCOMMIT ON case of the refusals test). Java runs the same cases (cobaltite-java tests/sql.rs includes cases.rs). Docs en/zh/ja: input.md (OpenESQL options), compatibility-notes.md note 19, evidence.md (T0234 record). Nothing compiled (box not for this task). Progress 80% = A+B code, tests, docs written; EC2 run and fixes left.

## Result

Uncommitted in worktree koopa-rs-t0234-openesql-remaining (14 files), nothing compiled yet.

Done (A, B of the plan):
- BEHAVIOR=UNOPTIMIZED accepted: cursors not declared read only scroll; COMMIT/ROLLBACK keep cursors open whatever CLOSE_ON_COMMIT/ROLLBACK say. Refused with it: scrolling FETCH of a FOR READ ONLY cursor, primitive directives, ANSI92ENTRY, SET SCROLLOPTION (HRDBRHSQLO08, GUID-643BE97C, GUID-F83D3B45, GUID-A6D23CA1, GUID-773F494B, HRDBRHSQLO05, HRDBRHESQL0Y).
- AUTOCOMMIT, TRANSACTION=AUTO, ESQLVERSION=2.0 (also CURSORCASE) accepted; SET AUTOCOMMIT ON now executes. Autocommit state per database in the description session (Rust sql.rs and Java CobolSql.java): SET AUTOCOMMIT ON/OFF overrides, BEGIN TRAN/TRANSACTION starts a transaction until COMMIT/ROLLBACK; in autocommit mode each other statement marks the open cursors ended_by "the commit of autocommit mode", so a FETCH needs its own answer (HRDBRHSQLO06, GUID-89019343, HRDBRHSQLO0K). [database] with connect is already refused for OpenESQL (to_database.rs:19).
- GEN-SQLCA not done: refusal kept (see Notes).
- Files: crates/cobaltite-rules/src/options.rs, crates/cobaltite-ir/src/sql.rs, crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-interp/tests/sql/cases.rs, docs/{,zh/,ja/}{input,compatibility-notes,evidence}.md. compatibility.md version table: no cell change (OpenESQL row stays ✔ ¹⁹; note 19 updated).

EC2 command:
- ec2.sh t0234-openesql-remaining 'F="test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-java --test sql 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "$F"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'

Risks to look at: name of the interp SQL test binary (assumed --test sql); "SET AUTOCOMMIT = OFF" parsing (ON is detected by ends_with("ON") on the words after the 2nd); whether DECLARE and BEGIN TRAN go through the post-processing of Executing::sql; javac warnings; manual_pages (the cited pages are in the doc comments of the two new tests).

## Notes for others
- 2026-12-23 01:23 procobol-engineer → pm: GEN-SQLCA (#51) should be its own task: a generated OpenESQL SQLCA (layout of HRDBRHESQL15) when the program defines none of SQLCA/SQLCODE/SQLSTATE needs semantics name resolution as for HiRDB (hirdb.rs, resolve.rs AddedSqlca), an IR area like hirdb_area, and Java; resolve.rs is in T0159's area. GUID-F3AFCCF2 also says "If SQLCODE is defined in the application, the generated copybook defines SQLCODE", which clashes with COBES0003 and needs reading/decision. Estimate M (2-3 h), after T0159 merges.
- 2026-12-23 01:23 procobol-engineer → pm: touched outside claims (no running task claims them): crates/cobaltite-ir/src/sql.rs, crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java, crates/cobaltite-interp/tests/sql/cases.rs, docs input/compatibility-notes/evidence (en/zh/ja). No semantics change.
- 2026-12-23 pm: dispatched (box down for this task; write uncommitted, pre-review, test in the next round).
- 2026-12-23 pm: GEN-SQLCA split to T0237 (author: semantics resolve.rs + IR + Java, 2-3 h). Pre-review dispatched.
