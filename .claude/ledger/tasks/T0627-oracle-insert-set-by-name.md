---
id: T0627
title: "Pro*COBOL: INSERT ... SET and BY NAME / BY POSITION (insert_set_clause, by_name_position_clause of SQL Language Reference 26)"
short: INSERT ... SET
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t1007-sql
branch: t1007-t0627-t0665
depends: T0622
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), crates/cobaltite-parser/tests/sql_insert.rs
---

## Brief

Seen in T0622: these forms of INSERT are not in the grammar and were not looked into. Find from which version they exist and whether Pro*COBOL's own manual allows them in static SQL (its precompiler grammar may be older than the server), then add them by version or refuse with the page. Medium: only the newest database has them.

## Time

- 2026-12-29 11:43 → (open) procobol-engineer (T1007, T0627 and T0665 together)

## Cases

Pages: SQL Language Reference 23ai, INSERT, chapter 18, pages 70 (diagrams), 78, 79; none in 21 (18-62) or 19. Pro*COBOL Developer's Guide 26, E.30: only VALUES and a subquery, as for t_alias.

| form | places | rows |
|---|---|---|
| SET a = v, ...; SET (..), (..); DEFAULT, NULL; with alias, RETURNING, AT, FOR n | static, multitable INSERT, PL/SQL block | PST-360, 363 |
| VALUES (..), (..) | static, PL/SQL block | PST-361, 363 |
| BY NAME, BY POSITION before SELECT, a parenthesis, WITH | static, PL/SQL block | PST-362 |
| host variable, host table, table with scalar, FOR n; SQLERRD(3) | run, Java, compiled (same library) | PST-363 |
| not of Pro*COBOL (Db2, OpenESQL) | refused before the run where a host variable is in it; strict mode of OpenESQL | PST-364 |
| strict mode by version; graph (columns written and read); remark lint.sql.values-first-element | check, graph, lint | PST-365, graph.rs |

## Log

- 2026-12-26 03:34 pm: created from the T0622 report.

## Result

## Notes for others
