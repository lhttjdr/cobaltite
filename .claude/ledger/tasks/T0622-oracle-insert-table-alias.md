---
id: T0622
title: "Pro*COBOL static SQL: INSERT INTO t alias (cols) VALUES refused as not understood"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 60
state: running
started: 2026-12-26 02:56
worktree: ../koopa-rs-t0622-insert-alias
branch: t0622-insert-alias
depends: T0605
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), src/{pro_cobol*,open_esql.rs} (alias of INSERT), cobaltite-ir/src/sql.rs (one refusal), cobaltite-graph/src/sql.rs, parser/tests/sql_insert.rs (new), interp/tests/sql/cases.rs (one test), cli/tests/{oracle,graph}.rs (one test each), docs using/input/sql.md
---

## Brief

Seen in T0605: insertStatement in SQL.kg has no t_alias, so static INSERT INTO t alias (cols) VALUES ... is refused as "not understood". Check the INSERT page of the SQL Language Reference (every version held in reference/) first: insert_into_clause, multi-table INSERT, and the alias with a subquery or RETURNING. If valid, add it with tests naming the page (grammar, run against Oracle, Java), golden full, docs en/zh/ja and the compatibility table if a claim changes.

## Time
- 2026-12-26 02:56 → (open) procobol-engineer

## Log

- 2026-12-26 02:18 pm: created from the T0605 report.
- 2026-12-26 03:00 procobol-engineer: evidence: t_alias is in insert_into_clause::= of INSERT in every SQL Reference from 9.0.1 (16-56) to 26 (chapter 18), in table_expression_clause::= of 8.1.5 (7-512, 7-517) to 8.1.7; 8.0 (4-452) has none; no AS; "You cannot specify t_alias during a multitable insert" (16-60 of 9.0.1 to 26). The INSERT of the Pro*COBOL guide (19, E.30) draws no alias; other SQL of the database is taken by the SQL Reference already (LOG ERRORS etc.), so this is too.
- 2026-12-26 03:06 procobol-engineer: grammar, strict mode (before 8.1.5, OpenESQL), SQLCHECK columns, graph columns, refusal without Pro*COBOL, tests and docs written; interp sql 224 of 224 before the last fix of the parser tests (progress: steps of the brief).

## Result

## Notes for others
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0622-insert-alias; estimate 0.7 h.
