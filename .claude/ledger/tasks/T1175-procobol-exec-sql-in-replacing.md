---
id: T1175
title: Pro*COBOL: EXEC SQL in the text of COPY REPLACING or REPLACE is accepted
short: Pro*COBOL：REPLACING 文本里的 EXEC SQL 未报错
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1175-sql-replacing
branch: t1175-sql-replacing
depends: [T1165]
claims: []
commits: [613d7d388, 8f30ae505, fb8fe7ee0, 1863081aa, d246f98e9, f5b0a92e3]
actual_min: 90
updated: 2026-12-30 12:43
progress: 100
batch: 301
---

## Brief

Found in T1165: EXEC SQL brought in by the text of REPLACING runs, though in a copybook it is refused; the precompiler does not see what COPY brings. Pages in design/procobol-copybooks.md (branch batch299). First: what the Pro*COBOL Programmer's Guide says of COPY, REPLACING and REPLACE; which forms run today; one rule, as the one of T1165.

## Log
- 2026-12-30 09:55 start: design and rows first; code of the lines, of Replacing and of CopyStatements read

- 2026-12-30 11:00 design, rows PHC-070 to 089, code, docs in three languages. Red before: 58 programs (selfcheck/T1175-logs/red-before.log), all valid look-alikes green
- 2026-12-30 11:00 a machine of the pool went away twice; the runs were started again

- 2026-12-30 11:49 return of 11:05: changes of REPLACE are noted at its statement with the text taken; REPLACE of a copybook; COMP to COMP-3; rows with text taken away; main merged

- 2026-12-30 12:43 return: the last word before a change is one of the program only; PHC-076v, w; batch 300 merged

## Time
- 2026-12-30 12:07 → 12:14 procobol-engineer (7 min)
- 2026-12-30 09:55 → 11:00 procobol-engineer (65 min)
- 2026-12-30 11:06 → 11:24 procobol-engineer (18 min; its last runs went on beside T1176)

## Result
- f5b0a92e3 (after the return of the code): a change behind a debugging line which is a comment is told. tests.log 3779 passed, 0 failed; precheck ok. Golden not again (cost rule): that of T1176, which contains this commit.
- 1863081aa (after the return): text taken away is asked by its place among the words, not by a tag.
- Commits 613d7d388 (code, tests, docs), 8f30ae505 (cases table only) in t1175-sql-replacing, from 167a4fc4f.
- One place for blocks and entries: crates/cobaltite-rules/src/pro_cobol_text.rs. The parser refuses blocks; the analysis refuses entries. Design: design/procobol-copybooks.md.
- Tests on 1863081aa: tests.log 3768 passed, 0 failed (171 binaries); suites.log golden full, 971 files, 0 differ; precheck with tests ok; controls A to G.
- Not run: suites with a real Oracle database (the change only refuses, before anything is sent).

## Notes for others
- T1176 settles this: `EXEC SQL LOB COPY :A TO :B END-EXEC` gives "preprocessing: Could not parse COPY :A TO :B END-EXEC." in check, lint and run, on main too: COPY inside a block is taken for a COPY statement.
- PREPROCESS(CP) behind COBSQL with a block in a copybook is told EXEC_IN_COPYBOOK, whose reason does not hold there (from the study, section 5; not looked at again).

## Decisions of the PM, 2026-12-30 09:56
D1: a block or an entry of which any word comes from a copybook, from REPLACING, or by REPLACE over a copybook is refused at every level, as in T1165. D2: USR013 is widened to entries of host variables and to COMP5 with REPLACE: one point for "does the precompiler carry out REPLACE". Web search (standard engine, English and Japanese, 2026-12-30): no page of Oracle or others tells what Pro*COBOL does with REPLACE; near pages are of Db2 only (REPLACE acts on the generated source). Record it in docs/evidence.
- 2026-12-30 11:08 pm: web search in Chinese too (standard engine): no page tells what Pro*COBOL does with REPLACE; Broadcom DBXMMPR does not expand COPY; Db2 as before.
