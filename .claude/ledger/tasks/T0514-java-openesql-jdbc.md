---
id: T0514
title: "Java: OpenESQL over JDBC (now refused as not in Java yet)"
owner: java-engineer
priority: medium
size: L
estimate_h: 4
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0513
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), crates/cobaltite-java runtime (CobolSql/CobolDatabase), tests, docs/using/input/openesql.md, compatibility README
kind: code
phases: [study, design, code, unit]
---

## Brief

T05140
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).

## Result

## Notes for others
