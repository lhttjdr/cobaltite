---
id: T0481
title: "LOB COPY with amount 0: DBMS_LOB.COPY likely ORA-21560; mock copies nothing"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 0.75
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0471
claims: LOB mock (Rust/Java), apps/cobaltite-cli/tests/oracle.rs LOB cases
---

## Brief

From T0471 (tasks/T0471-lob-mock-differences.md, Open): EXEC SQL LOB COPY with amount 0 probably raises ORA-21560 in DBMS_LOB.COPY (check the DBMS_LOB 19 page, reference/oracle/plsql-packages-19/DBMS_LOB.html), but the mock copies nothing. Read the page, measure on Oracle Free (task slot), make the mock (Rust and Java) match or refuse; tests naming the page; docs en/zh/ja.

## Time

## Log

- 2026-12-25 pm: created from T0471 report.

## Result

## Notes for others
