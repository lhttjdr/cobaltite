---
id: T1091
title: EXECUTE of a prepared query (run stops with a client error, Java gives 0); := as default of a parameter in a static block is refused
short: Pro*COBOL：EXECUTE 查询语句、:= 默认值
state: running
priority: high
size: S
estimate_h: 2
owner: docs-writer
worktree: /home/demo/Workspaces/koopa-rs-t1091-execute-prepared-query
branch: t1091-execute-prepared-query
depends: [[T1040]]
claims: [[crates/cobaltite-description/src/sql.rs, crates/cobaltite-grammars]]
progress: 0
batch: 295
---

## Brief

Two findings of T1024/T1040. (1) The guide 9-8 says a statement of EXECUTE cannot be a query: what the database answers, and one behaviour in run, compiled and Java. (2) := is a valid default of a parameter (PL/SQL Language Reference); only DEFAULT is understood. Rows, tests at Oracle.

## Log

## Time
- 2026-12-29 10:44 → (open) docs-writer

## Result

## Notes for others
