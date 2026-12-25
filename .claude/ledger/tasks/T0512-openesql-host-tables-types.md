---
id: T0512
title: "OpenESQL through ODBC: host tables, binary columns, COMP-1/2 as SQL_DOUBLE, texts cut with SQLWARN1"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0511
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05120
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).

## Result

## Notes for others
