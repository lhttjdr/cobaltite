---
id: T0652
title: Graph SQL - tests for WITH in HAVING and CONNECT BY, and a real column INTERVAL
short: 图里的 SQL 测试
state: ready-to-merge
worktree: ../koopa-rs-t0652-graph-small
branch: t0652-graph-small
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.2
depends: [T0633]
actual_min: 8
progress: 100
started: 2026-12-29 00:12
finished: 2026-12-29 00:28
commits: [4c1ba3acf]
updated: 2026-12-29 00:28
---

## Brief

From the re-review of 4995404c0; take it with the next graph or SQL grammar change.

- A nested WITH in HAVING and in CONNECT BY (sql_update.rs has WHERE, join ON and WITH UR only).
- `UPDATE T1 SET A = INTERVAL WHERE K = 1` gives `READS column:T1.INTERVAL`.

## Log
- 2026-12-26 09:59 pm: created.
- 2026-12-29 00:28 grammar-engineer: committed 4c1ba3acf, tests green (Result).

## Time
- 2026-12-29 00:12 → 00:28 grammar-engineer (8 min; one session of 16 min for T0652 and T0658)

## Result

- Decision: `READS column:T1.INTERVAL` is right, so no code changed. INTERVAL is not reserved in Oracle (SQL Language Reference 26, 19, 11.2, appendix E) nor in Db2 (SC27-8859-02, p. 2385), and ADMIN_TASK_LIST of Db2 has a column INTERVAL (p. 674). The review of T0633 (2026-12-26 09:58) said the same. ODBC and "Future Keywords" of Transact-SQL list it, but do not reserve it.
- Tests only: `a_column_named_interval` (cli graph.rs), `with_in_having_and_connect_by` (parser sql_update.rs; hint and query, START WITH before and after). SQL.kg unchanged, so no golden run.
- Tests, dev machine: semantics, graph, lint (all), parser sql_update, rules manual_pages, cli lint: 358 passed, 0 failed; cli graph: 71 passed, 0 failed, 2 ignored; `cargo check --workspace --tests`: 0 warnings. Not run: golden, NIST.

## Note of the PM

Merge only the tip 2a690a77c (T0652, T0658, T0867): 6fc4f17eb alone fails `dialect_questions`.
