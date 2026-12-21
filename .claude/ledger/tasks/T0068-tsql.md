---
id: T0068
title: "T-SQL: an interpreter for the procedures COBOL calls through OpenESQL"
owner: manual-researcher
state: planned
priority: high
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0063]
claims:
  - docs/evidence.md
  - docs/input.md
evidence: []
commits: []
updated: 2026-12-21 23:29
---

## Brief

Only the part of T-SQL that SQL Server procedures called from COBOL through OpenESQL need (variables, IF and WHILE, TRY/CATCH, functions, temporary tables), as far as programs ask for it (input.md).

Design: docs/input.md, "The interpreter of PL/SQL" and the table before it (one shared embedded-SQL frame; each procedural language its own crate after its manual and error codes; not a mode of crates/cobaltite-plsql). The PL/SQL interpreter is the model for structure only.

Step 1 (this task): research only, after T0063 has settled how the database is reached. Find the manual pages (language reference, SQLCODE/SQLSTATE), record the search in docs/evidence.md and the conclusion in docs/input.md (en/zh/ja); propose the units of implementation (owner procobol-engineer, sizes). Never compare with vendor products by running them.

## Time

## Log

- 2026-12-21 23:29 PM: entered on the user's request of 2026-12-21 (make the architecture consistent with input.md: interpreters per procedural language); drawn in grey in docs/architecture.svg

## Result

## Notes for others
