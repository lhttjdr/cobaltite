---
id: T0471
title: "LOB mock vs Oracle: FILECLOSEALL with no open file (ORA-22289) and LOADFROMFILE 0 on an opened BFILE (ORA-21560)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0471-lob-mock-differences
branch: t0471-lob-mock-differences
depends: T0380
claims: crates/cobaltite-description/src/lob*, Java LOB mock, apps/cobaltite-cli/tests/oracle*.rs (LOB cases)
---

## Brief

Measured by T0380 on Oracle Free 23.26.4 (tasks/T0380-ub-sql-rest.md, Notes for others): DBMS_LOB.FILECLOSEALL with no file open raises ORA-22289, but the mock gives no error; LOADFROMFILE of amount 0 on an opened BFILE raises ORA-21560, but both the Rust and Java paths load nothing without error. Make the mock (Rust and Java) and the database path agree with the measurement, or register the point; tests at the place, Oracle suite, docs en/zh/ja.

## Time

## Log

- 2026-12-25 08:22 pm: created from T0380's notes.

## Result

## Notes for others
- 2026-12-25 08:45 pm: from T0380 review doubt: the LOAD-0 test program stops before ROLLBACK/DROP, so CBL_LP may be left with a row lock; make the lob test steps clean up or tolerate ORA-00054. Source: tasks/T0380-ub-sql-rest.md
- 2026-12-25 10:04 pm: from T0454 re-review: add an Oracle program writing X'822041' with AMOUNT 2 into a CLOB at a JA16SJIS database (measure what it stores), to pin bytes_of_sent_chars at the WRITE place. Source: tasks/T0454-decode-shown-java.md
- 2026-12-25 10:47 pm: dispatched code-first (box down; user 09:36 "派").
