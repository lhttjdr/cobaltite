---
id: T0062
title: "Db2: run EXEC SQL against a real Db2 database"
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
depends: []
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

Today EXEC SQL of Db2 runs only with the answers of the input description (docs/input.md, docs/compatibility.md). Plan: `[database] kind = "db2"` that sends the statements to a real Db2 (LUW through its CLI, z/OS through DRDA), as Oracle goes through ODPI-C, and JDBC in Java. Find the Db2 manuals that define the CLI/DRDA calls, SQLCA/SQLDA filling and the type mapping; which Db2 to test against (Db2 Community Edition).

Design (docs/input.md, "The interpreter of PL/SQL" and the table before it, around line 1488–1536): the embedded-SQL frame is shared; each database's procedural language gets its own interpreter crate. As with Oracle's `[database] plsql = "database" | "interpreter" | "mock"`, decide how this database's procedural SQL is run (the database, Cobaltite's interpreter, or the answers), and which real database checks it (input.md: Db2/SQL Server followed by manuals; PostgreSQL/MySQL can run as open databases).

Step 1 (this task): research only. Find what the manuals say and record the page IDs; write the search record to docs/evidence.md and the conclusion to docs/input.md (en/zh/ja). Then propose to the PM how to split the implementation (owner, sizes, what is refused). Done: the conclusion is in the docs and the cited pages pass `cargo test -p cobaltite-rules --test manual_pages` (or are listed for the implementing task). Never compare with vendor compilers.

## Time

## Log

- 2026-12-21 23:21 PM: entered on the user's request of 2026-12-21 ("都是要做的"): planned subsystems and databases, drawn in grey in docs/architecture.svg; see docs/todo.md "Subsystems and databases still to come"
- 2026-12-21 23:29 PM: brief extended with the design of input.md (one interpreter per procedural language; database/interpreter/mock)

## Result

## Notes for others
