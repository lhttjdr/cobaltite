---
id: T1040
title: Pro*COBOL: the ROWID for CURRENT OF is not kept per runtime context
short: Pro*COBOL：多个上下文时的 CURRENT OF
state: merged
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree: /home/demo/Workspaces/koopa-rs-join-sql2-294
branch: join-sql2-294
depends: [T1028]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 100
batch: 296
commits: [4ae19bbb7, 9e17b6ef0]
---

## Brief

current_rows is one for the program, by cursor name. With several runtime contexts the UPDATE or DELETE ... WHERE CURRENT OF may take the row of another context: a silent wrong change. Page, rows, tests with two contexts, Rust and Java.

## Cases

G = Pro*COBOL Programmer's Guide 10.2, 12-6, 12-7, 5-12. Rows in design/cases/procobol-statements.tsv, at the database, run, compiled and Java.

| Case | Expected | Row |
| --- | --- | --- |
| the same cursor fetched in two contexts, UPDATE in both | each changes its own row | PST-327 |
| FETCH without a row in one, DELETE in the other | the row of its own context | PST-328 |
| fetched in the default context, open without FETCH in another, UPDATE there | SQL-02118, no row; the default one still has its row | PST-329 |
| COMMIT, ROLLBACK or DROP in another context, or at another AT, than that of a LOB, with the answers (13-3, 13-7, 13-9) | locator, open LOB and unflushed write stay; the end of its own session has the rules as before | PCR-110 |
| the same at the database | COMMIT of its own context is 0 after LOB CLOSE | PST-330 |
| a statement which reads a locator got at another connection or in another context (13-3, 13-7) | refused before it runs, with answers and at a database | PCR-111, PST-331 |
| a cursor in doubt (`ahead_doubt`) in one context | counts in that context only | (in the swap of the context) |

## Log

- 2026-12-29 14:52: in 9e17b6ef0 (branch sql-tree-295, the joined SQL tree with main f8c6d4dc7), checked, tested and green: precheck, golden full, Oracle at AL32UTF8 and JA16SJIS, ODBC. Waits for the batch.
- 2026-12-29 08:58 Table, code, tests and guide written; nothing compiled or run with cargo (javac, rustfmt parse, precheck.py text clean). Waits for the joined tree and a pool machine.
- 2026-12-29 LOBs by session added (PCR-110, PST-330). The old binary shows the defect: ROLLBACK of the default connection closed the LOB open at DB1 (ISOPEN 0). javac, precheck.py text clean; no cargo.
- 2026-12-29 On join-sql-294 as ~/.cobaltite/patches/batch294/join-sql/10-t1040.patch; worktree koopa-rs-join-sql2-294 (tree 1d1f51ee9), tests in commands2.txt. Nothing compiled or run with cargo.
- 2026-12-29 Locators of another session (`Locator::of`, `locators_of_session`) and `ahead_doubt` by context added; first run in the pool: check without warnings, the test of another session's transactions green.
- 2026-12-29 10:43 Tests of 08 to 10 (i-00fed5add32d3fd2d, on the tree of join-sql-294): check of the workspace without warnings; description, ir, interp, java, rules and five test files of the cli; Oracle PST2, PST3 and current_of. All green in the end; what was red (RETURNING into a descriptor, PST215) was of 01 to 07 and is corrected there.
- 2026-12-29 10:43 Review by reading: ASSIGN corrected in sql.md (en, zh, ja), what is new with a database told, the case added to the test of locators, PST-344 (`ahead_doubt` with two contexts) and PST-345 (ASSIGN at a database), green in run, compiled and Java.

- 2026-12-29: on e75cb6586 as branch join-sql3-295, tip 251feb905 (T1024 d3ddb478b, T1036 597e50d83, T1040 251feb905): no conflict, the diffs are the same as reviewed. Not compiled or tested on this base.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 09:17 → 10:44 docs-writer, with T1024, T1036 and T1039 in one tree: tests, corrections, commits

## Result

Commit 4ae19bbb7. Waits for the new main of batch 295.
Patch: ~/.cobaltite/patches/batch294/t1024/t1040.patch, on t1036.patch.
- `Session::current_rows` is swapped with the open cursors (`swap_context`, `Contexted`; `swapContext` in Java).
- Affected: a program with several contexts and a cursor of the same name in more than one; told in docs/using/input/databases.md, CURRENT OF (en, zh, ja).
- LOBs of the answers: `Session::transactions` by context and AT (`lob::SessionKey`), `Lob::opened_in`, `Locator::written_in`; COMMIT, ROLLBACK, REQUEST and data definition look only at their own session. Rust and Java. Affected: programs with LOBs in several contexts or connections, with the answers; docs/using/input/sql.md (en, zh, ja).
- A locator of `ALLOCATE` alone belongs to no session; locators in blocks of PL/SQL and in CALL are not looked at.

## Notes for others
