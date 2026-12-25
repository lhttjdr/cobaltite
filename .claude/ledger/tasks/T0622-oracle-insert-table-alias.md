---
id: T0622
title: "Pro*COBOL static SQL: INSERT INTO t alias (cols) VALUES refused as not understood"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0605
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), apps/cobaltite-cli/tests/oracle.rs
---

## Brief

Seen in T0605: insertStatement in SQL.kg has no t_alias, so static INSERT INTO t alias (cols) VALUES ... is refused as "not understood". Check the INSERT page of the SQL Language Reference (every version held in reference/) first: insert_into_clause, multi-table INSERT, and the alias with a subquery or RETURNING. If valid, add it with tests naming the page (grammar, run against Oracle, Java), golden full, docs en/zh/ja and the compatibility table if a claim changes.

## Time

## Log

- 2026-12-26 02:18 pm: created from the T0605 report.

## Result

## Notes for others
