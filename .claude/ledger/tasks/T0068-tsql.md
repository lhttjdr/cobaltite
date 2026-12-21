---
id: T0068
title: "T-SQL: an interpreter for the procedures COBOL calls through OpenESQL"
owner: manual-researcher
state: running
priority: high
size: M
estimate_h: 1
actual_min: 0
progress: 5
started: 2026-12-22 03:28
finished:
worktree: ../koopa-rs-t0068-tsql-research
branch: t0068-tsql-research
depends: [T0063]
claims: [docs/{,zh/,ja/}evidence.md #tsql, docs/{,zh/,ja/}input.md T-SQL paragraph]
  - docs/evidence.md
  - docs/input.md
evidence: []
commits: []
updated: 2026-12-22 03:28
---

## Brief

Only the part of T-SQL that SQL Server procedures called from COBOL through OpenESQL need (variables, IF and WHILE, TRY/CATCH, functions, temporary tables), as far as programs ask for it (input.md).

Design: docs/input.md, "The interpreter of PL/SQL" and the table before it (one shared embedded-SQL frame; each procedural language its own crate after its manual and error codes; not a mode of crates/cobaltite-plsql). The PL/SQL interpreter is the model for structure only.

Step 1 (this task): research only, after T0063 has settled how the database is reached. Find the manual pages (language reference, SQLCODE/SQLSTATE), record the search in docs/evidence.md and the conclusion in docs/input.md (en/zh/ja); propose the units of implementation (owner procobol-engineer, sizes). Never compare with vendor products by running them.

## Time
- 2026-12-22 03:28 → (open) manual-researcher

## Log

- 2026-12-21 23:29 PM: entered on the user's request of 2026-12-21 (make the architecture consistent with input.md: interpreters per procedural language); drawn in grey in docs/architecture.svg
- 2026-12-22 03:28 manual-researcher: started research phase; worktree ../koopa-rs-t0068-tsql-research (branch t0068-tsql-research from main 0cd0f0586)
- 2026-12-22 03:39 manual-researcher: MF pages read: CALL iaq1742951816041, EXECSP gmc1742952483983, yiw1742952217328, GET NEXT RESULT SET qez1742952484255, DECLARE CURSOR vrs1742952484075, txg1742951277566 (tested SQL Server 2017/2019/2022/2025), NE 3.0 dbesql.htm 7.12; 19 Microsoft Learn pages fetched into reference/microsoft/sql-server-tsql/ (sources.tsv; gitignored). progress 50 (research done; docs to write)

## Result

## Notes for others
