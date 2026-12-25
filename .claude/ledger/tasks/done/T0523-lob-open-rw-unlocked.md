---
id: T0523
title: "OPEN READ WRITE of a LOB whose row is not locked succeeds with the answers (Oracle: ORA-22292)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 46
progress: 100
state: merged
worktree: ../koopa-rs-t0523-lob-open-copy
branch: t0523-lob-open-copy
depends: T0508
claims: crates/cobaltite-description/src/sql/lob (answers path), Java LOB answers
---

## Brief

Wrong result: outside a transaction, OPEN READ WRITE of a table LOB whose row is not locked succeeds with the answers (description file), while Oracle gives ORA-22292 at the OPEN (measured by T0508). Find the page (LOB guide / Pro*COBOL 13) for ORA-22292 at OPEN; if settled, implement; else extend the T0508 point design (USQ061 or a new USQ code from the registry). Reuse lob::cannot_lock / Session::locks_maybe.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 15:49 → 16:28 procobol-engineer (39 min)
- 2026-12-25 17:00 → 17:07 procobol-engineer (7 min)

## Log

- 2026-12-25 pm: created from T0508 report.
- 2026-12-25 15:50 procobol-engineer: started in worktree at 78e1c7f0c.
- 2026-12-25 16:06 procobol-engineer: measured on Oracle Free 23.26.4 (task container, sqlplus): ORA-22292 'cannot open a LOB in read/write mode without a transaction' with no tx, after SAVEPOINT, UPDATE of no row, LOCK TABLE, SET TRANSACTION RO, failed INSERT, DDL, temp-LOB writes; opened after UPDATE of a row or FOR UPDATE (other row too); 22292 before 22293; temp LOB opens RW without tx. Page: Database Error Messages 19 E95938-07 84-11 (10.2 14-43) names ORA-22292 with cause -> documented error, no USQ point. Code: lob.rs opened_without_transaction + documented_by; CobolSql openedWithoutTransaction + documentedBy; tests cases.rs lob_open_read_write_without_transaction, oracle.rs lob_open_read_write_without_transaction_84_11; docs sql.md, compatibility, evidence en/zh/ja. progress 60 (code+docs written, not compiled).

- 2026-12-25 16:29 procobol-engineer: EC2: check --workspace --tests 0 warnings; interp sql lob 3/3, java sql lob 4/4. Committed b6be94adb (T0523). Oracle run (tools/oracle-test.sh lob_open_read_write) failed to start: oracle-db.sh sourced without COBALTITE_ORACLE_KEEP=1 tried a throwaway container on port 1521 (in use); rerun with KEEP=1 together with T0524. progress 85.
- 2026-12-25 16:52 procobol-engineer: Oracle task slot (tools/oracle-test.sh lob, KEEP=1): lob_open_read_write_without_transaction_84_11 ok, lob_points_measured_usq060_usq061 ok, lob_points_measured_usq006_usq007_usq008 ok, description oracle lob 1/1. progress 100.
- 2026-12-25 16:58 reviewer (b6be94adb, 93b115892): RETURN, 1 must-fix. (1) sql.rs REQUEST branch (~2465) and CobolSql.java ~5621 call transaction_ended after REQUEST BEGIN, clearing locks_maybe; REQUEST BEGIN replaces the connection only when validation fails (Pro*COBOL 26, 5.10; reference/oracle/pro-cobol-26-programmers-guide-ja/embedded-SQL.html) and otherwise keeps the transaction. Scenario: UPDATE T SET K = 1 (a row); REQUEST BEGIN; SELECT C INTO :CL FROM T (no FOR UPDATE); LOB OPEN :CL READ WRITE -> answers give ORA-22292 at every level, the database opens it. Fix: keep locks_maybe after REQUEST BEGIN (REQUEST END rolls back per 5.10, so clearing stays right there), Rust and Java, with a test of both (BEGIN refused at every level, END -> 22292). The same fix corrects USQ061 at measured after REQUEST BEGIN (T0508). Otherwise OK: 22292 before USQ007, temp LOB, FOR UPDATE, SAVEPOINT, COMMIT, DDL; other may-lock cases refused (conservative); default/measured/unguaranteed tested; NLS refusal before output; Rust/Java equal; Oracle test pins DB, answers, Java; docs en/zh/ja and compatibility present.
- 2026-12-25 17:07 procobol-engineer: review fixes in aefabdffa: (T0523) REQUEST BEGIN re-marks locks_maybe after transaction_ended (sql.rs, CobolSql.java; 26, 5.10), REQUEST END still clears; tests: OPEN READ WRITE after UPDATE+REQUEST BEGIN refused at default/measured/unguaranteed, after REQUEST END ORA-22292; T0508 COPY into unlocked after REQUEST BEGIN refused at every level, after REQUEST END USQ061 measured 22920; sql.md en/zh/ja sentence. (T0524) evidence/sql.md en/zh/ja T0508 summary: nothing left holds for COPY only. EC2: check 0 warnings, interp sql 182/182, java sql lob 4/4, java sql request 2/2.
- 2026-12-25 17:08 reviewer re-review aefabdffa: PASS. REQUEST BEGIN re-marks locks_maybe after transaction_ended (sql.rs 2472, CobolSql.java 5622, same key), REQUEST END clears it; tests: UPDATE+REQUEST BEGIN -> OPEN RW refused at default/measured/unguaranteed, nothing shown; UPDATE+REQUEST END -> 22292 at each level; T0508 COPY: BEGIN refused everywhere, END -> USQ061 measured 22920. Docs en/zh/ja sql.md and evidence bullet (COPY only) fixed.
## Result
- Commit b6be94adb in t0523-lob-open-copy (T0524 follows in 93b115892, same branch).
- ORA-22292 is named with its cause by Database Error Messages 19 (E95938-07) 84-11 (10.2, 14-43): no USQ point (no new code taken). Measured (Oracle Free 23.26.4, sqlplus): the transaction which counts is one which changed or locked a row; 22292 also after SAVEPOINT, UPDATE of no row, LOCK TABLE, SET TRANSACTION READ ONLY, failed INSERT, DDL; before 22293 (USQ007); temporary LOB opens RW without one.
- Answers (lob.rs opened_without_transaction, documented_by; CobolSql openedWithoutTransaction, documentedBy): ORA-22292 when no statement since the end of the transaction may lock rows (lob::cannot_lock); refused at every level after one which may.
- Refusals added, each tested at its place: (1) every level after a statement which may lock rows -> cases.rs lob_open_read_write_without_transaction (default, USQ=measured, USQ=unguaranteed; nothing displayed); (2) ORA-22292 text with NLS_LANG JAPANESE -> same fn. 22292 itself at default and at measured/unguaranteed, no notice reached.
- Tests: check --workspace --tests 0 warnings; interp sql lob 3/3; java sql lob 4/4; rules unspecified_sql 3/3, unspecified 21/21, manual_pages 9/9; Oracle: lob_open_read_write_without_transaction_84_11 (run DB, run answers, Java answers, Java JDBC) ok, T0508 lob tests ok.
- Docs en/zh/ja: using/input/sql.md (LOBs: errors of Database Error Messages), dialects/compatibility/README.md (Pro*COBOL note 17), evidence/sql.md (T0523 entry with table).

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
- 2026-12-25 16:54 pm: b6be94adb/93b115892 verified; review dispatched. Note: oracle-test.sh needs COBALTITE_ORACLE_KEEP=1 on the task slot (port clash) -> check in T0402 docs.
- 2026-12-25 16:59 pm: review returned (T0523 REQUEST BEGIN clears locks_maybe; T0524 evidence wording). Sent back.
- 2026-12-25 17:08 pm: aefabdffa verified; re-review sent.
- 2026-12-25 17:09 pm: re-review PASS; ready-to-merge.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
