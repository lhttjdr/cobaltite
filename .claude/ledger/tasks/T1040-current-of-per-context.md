---
id: T1040
title: Pro*COBOL: the ROWID for CURRENT OF is not kept per runtime context
short: Pro*COBOL：多个上下文时的 CURRENT OF
state: blocked
priority: high
size: S
estimate_h: 2
owner: procobol-engineer
worktree:
branch:
depends: [T1028]
claims: [crates/cobaltite-description, crates/cobaltite-java]
progress: 70
batch: 294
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

## Log
- 2026-12-29 08:58 Table, code, tests and guide written; nothing compiled or run with cargo (javac, rustfmt parse, precheck.py text clean). Waits for the joined tree and a pool machine.

## Time

## Result
Patch: ~/.cobaltite/patches/batch294/t1024/t1040.patch, on t1036.patch.
- `Session::current_rows` is swapped with the open cursors (`swap_context`, `Contexted`; `swapContext` in Java).
- Affected: a program with several contexts and a cursor of the same name in more than one; told in docs/using/input/databases.md, CURRENT OF (en, zh, ja).

## Notes for others
