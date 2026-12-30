---
id: T1175
title: Pro*COBOL: EXEC SQL in the text of COPY REPLACING or REPLACE is accepted
short: Pro*COBOL：REPLACING 文本里的 EXEC SQL 未报错
state: running
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1175-sql-replacing
branch: t1175-sql-replacing
depends: [T1165]
claims: []
progress: 0
batch: 300
---

## Brief

Found in T1165: EXEC SQL brought in by the text of REPLACING runs, though in a copybook it is refused; the precompiler does not see what COPY brings. Pages in design/procobol-copybooks.md (branch batch299). First: what the Pro*COBOL Programmer's Guide says of COPY, REPLACING and REPLACE; which forms run today; one rule, as the one of T1165.

## Log
- 2026-12-30 09:55 start: design and rows first; code of the lines, of Replacing and of CopyStatements read

## Time
- 2026-12-30 09:55 → (open) procobol-engineer

## Result

## Notes for others

## Decisions of the PM, 2026-12-30 09:56
D1: a block or an entry of which any word comes from a copybook, from REPLACING, or by REPLACE over a copybook is refused at every level, as in T1165. D2: USR013 is widened to entries of host variables and to COMP5 with REPLACE: one point for "does the precompiler carry out REPLACE". Web search (standard engine, English and Japanese, 2026-12-30): no page of Oracle or others tells what Pro*COBOL does with REPLACE; near pages are of Db2 only (REPLACE acts on the generated source). Record it in docs/evidence.
