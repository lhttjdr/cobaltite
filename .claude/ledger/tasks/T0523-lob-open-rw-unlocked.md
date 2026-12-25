---
id: T0523
title: "OPEN READ WRITE of a LOB whose row is not locked succeeds with the answers (Oracle: ORA-22292)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 60
state: running
worktree: ../koopa-rs-t0523-lob-open-copy
branch: t0523-lob-open-copy
depends: T0508
claims: crates/cobaltite-description/src/sql/lob (answers path), Java LOB answers
---

## Brief

Wrong result: outside a transaction, OPEN READ WRITE of a table LOB whose row is not locked succeeds with the answers (description file), while Oracle gives ORA-22292 at the OPEN (measured by T0508). Find the page (LOB guide / Pro*COBOL 13) for ORA-22292 at OPEN; if settled, implement; else extend the T0508 point design (USQ061 or a new USQ code from the registry). Reuse lob::cannot_lock / Session::locks_maybe.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 15:49 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0508 report.
- 2026-12-25 15:50 procobol-engineer: started in worktree at 78e1c7f0c.
- 2026-12-25 16:06 procobol-engineer: measured on Oracle Free 23.26.4 (task container, sqlplus): ORA-22292 'cannot open a LOB in read/write mode without a transaction' with no tx, after SAVEPOINT, UPDATE of no row, LOCK TABLE, SET TRANSACTION RO, failed INSERT, DDL, temp-LOB writes; opened after UPDATE of a row or FOR UPDATE (other row too); 22292 before 22293; temp LOB opens RW without tx. Page: Database Error Messages 19 E95938-07 84-11 (10.2 14-43) names ORA-22292 with cause -> documented error, no USQ point. Code: lob.rs opened_without_transaction + documented_by; CobolSql openedWithoutTransaction + documentedBy; tests cases.rs lob_open_read_write_without_transaction, oracle.rs lob_open_read_write_without_transaction_84_11; docs sql.md, compatibility, evidence en/zh/ja. progress 60 (code+docs written, not compiled).

## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
