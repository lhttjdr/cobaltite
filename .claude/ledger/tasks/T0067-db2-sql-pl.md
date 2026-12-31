---
id: T0067
title: "Db2 SQL PL: an interpreter of its own"
owner: manual-researcher
state: todo
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0062]
claims:
  - docs/evidence.md
  - docs/input.md
evidence: []
commits: []
updated: 2026-12-21 23:29
kind: code
phases: [study, design, code, unit]
---

## Brief

Db2's procedural language SQL PL (compound statements, handlers, cursors, dynamic SQL) with Db2's SQLCODE and SQLSTATE, for CALL of procedures and compound statements in EXEC SQL, run without a database or checked against one.

Design: docs/input.md, "The interpreter of PL/SQL" and the table before it (one shared embedded-SQL frame; each procedural language its own crate after its manual and error codes; not a mode of crates/cobaltite-plsql). The PL/SQL interpreter is the model for structure only.

Step 1 (this task): research only, after T0062 has settled how the database is reached. Find the manual pages (language reference, SQLCODE/SQLSTATE), record the search in docs/evidence.md and the conclusion in docs/input.md (en/zh/ja); propose the units of implementation (owner procobol-engineer, sizes). Never compare with vendor products by running them.

## Time

## Log

- 2026-12-21 23:29 PM: entered on the user's request of 2026-12-21 (make the architecture consistent with input.md: interpreters per procedural language); drawn in grey in docs/architecture.svg

## Result

## Notes for others
