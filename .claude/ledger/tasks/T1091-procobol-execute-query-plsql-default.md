---
id: T1091
title: PL/SQL - EXECUTE of a query, which the guides forbid
short: Pro*COBOL：EXECUTE 查询语句、:= 默认值
state: running
priority: high
size: S
estimate_h: 2
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t1091-execute-prepared-query
branch: t1091-execute-prepared-query
depends: [T1040]
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-grammars]
progress: 0
batch: 295
---

## Brief

Two findings of T1024/T1040. (1) The guide 9-8 says a statement of EXECUTE cannot be a query: what the database answers, and one behaviour in run, compiled and Java. (2) := is a valid default of a parameter (PL/SQL Language Reference); only DEFAULT is understood. Rows, tests at Oracle.

## Log
- Finding 2 (`:=` as default of a parameter) is no defect: every form is accepted by `check --for run` (fixed format), and `crates/cobaltite-parser/tests/plsql.rs` has `PROCEDURE P (A IN NUMBER := 1, ...)`. My check had a line of 96 columns, cut at 72; the red test probably had a variable after a subprogram, which declare_section does not allow. No change of the grammar.
- Finding 1, cases: (1) EXECUTE of a prepared SELECT, WITH or `(SELECT`: refused, new point USQ130; (2) EXECUTE IMMEDIATE of one: same; (3) `unguaranteed`: executed, rows discarded, SQLCODE 0; (4) `measured`: refused; (5) no connection: -1012; (6) PREPARE failed: -1003 first; (7) other connection: USQ126 first; (8) FOR or host tables: refused at every level; (9) OPEN of a query, EXECUTE of an INSERT, OpenESQL (USQ063): as before. Run, compiled, Java; with answers and at Oracle. Places: `executes_query` after `not_parsed` in sql.rs, `executesQuery` in CobolSql.java, open and close of the query in to_database.rs. Nothing in the tree yet.

## Time
- 2026-12-29 10:44 → (open) docs-writer

## Result

## Notes for others
