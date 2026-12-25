---
id: T0509
title: "OpenESQL: no-row UPDATE/DELETE marks connection dirty; side-effect SELECT; CONNECT RESET with uncommitted; small open items"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0509-openesql-dirty-flag
branch: t0509-openesql-dirty-flag
depends: T0144
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05090
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).

## Result

## Notes for others
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
