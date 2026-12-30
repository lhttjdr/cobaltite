---
id: T1175
title: Pro*COBOL: EXEC SQL in the text of COPY REPLACING or REPLACE is accepted
short: Pro*COBOL：REPLACING 文本里的 EXEC SQL 未报错
state: review
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1175-sql-replacing
branch: t1175-sql-replacing
depends: [T1165]
claims: []
commits: [613d7d388, 8f30ae505]
actual_min: 65
updated: 2026-12-30 11:00
progress: 100
batch: 300
---

## Brief

Found in T1165: EXEC SQL brought in by the text of REPLACING runs, though in a copybook it is refused; the precompiler does not see what COPY brings. Pages in design/procobol-copybooks.md (branch batch299). First: what the Pro*COBOL Programmer's Guide says of COPY, REPLACING and REPLACE; which forms run today; one rule, as the one of T1165.

## Log
- 2026-12-30 09:55 start: design and rows first; code of the lines, of Replacing and of CopyStatements read

- 2026-12-30 11:00 design, rows PHC-070 to 089, code, docs in three languages. Red before: 58 programs (selfcheck/T1175-logs/red-before.log), all valid look-alikes green
- 2026-12-30 11:00 a machine of the pool went away twice; the runs were started again

## Time
- 2026-12-30 09:55 → 11:00 procobol-engineer (65 min)

## Result
- Commits 613d7d388 (code, tests, docs), 8f30ae505 (cases table only) in t1175-sql-replacing, from 167a4fc4f.
- One place for blocks and entries: crates/cobaltite-rules/src/pro_cobol_text.rs. The parser refuses blocks; the analysis refuses entries. Design: design/procobol-copybooks.md.
- Tests: selfcheck/T1175-logs/tests.log 3688 passed, 0 failed (163 binaries); suites.log golden full, 971 files, 0 differ; the three controls bite (controlA to C).
- Not run: suites with a real Oracle database (the change only refuses, before anything is sent).
- Limit, in the design: COMP5=YES and REPLACE which takes a binary USAGE away is not told.

## Notes for others
- `EXEC SQL LOB COPY :A TO :B END-EXEC` gives "preprocessing: Could not parse COPY :A TO :B END-EXEC." in check, lint and run, on main too: COPY inside a block is taken for a COPY statement.
- PREPROCESS(CP) behind COBSQL with a block in a copybook is told EXEC_IN_COPYBOOK, whose reason does not hold there (from the study, section 5; not looked at again).

## Decisions of the PM, 2026-12-30 09:56
D1: a block or an entry of which any word comes from a copybook, from REPLACING, or by REPLACE over a copybook is refused at every level, as in T1165. D2: USR013 is widened to entries of host variables and to COMP5 with REPLACE: one point for "does the precompiler carry out REPLACE". Web search (standard engine, English and Japanese, 2026-12-30): no page of Oracle or others tells what Pro*COBOL does with REPLACE; near pages are of Db2 only (REPLACE acts on the generated source). Record it in docs/evidence.
- 2026-12-30 11:08 pm: web search in Chinese too (standard engine): no page tells what Pro*COBOL does with REPLACE; Broadcom DBXMMPR does not expand COPY; Db2 as before.
