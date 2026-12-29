---
id: T1053
title: OpenESQL: forms whose result the page gives are refused: second OPEN, FETCH of an unopened cursor, NULL without an indicator, EXECUTE IMMEDIATE returning rows
short: OpenESQL：有结果却被拒绝的写法
state: blocked
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t1053-openesql-refused
branch:
depends: [T1051]
claims: [crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java]
progress: 80
batch: 294
---

## Brief

Defect 5 of the audit T0901. The guide (three languages) and tests say that the page is silent on the second OPEN: wrong. Decision of the PM: a wrong column count and too long a text stay checks of the description, as they are mistakes in the answers the user wrote.

## Cases

design/cases/opentp1-openesql.tsv: OES-014, 015, 017, 024 to 027, 033, 049.

## Log

- SQLCODE of a FETCH of a cursor which is not open: not on pih1742952490398, but rbd1742951809525 has -19519 for -501 of Db2 (docs/evidence/sql.md).
- ODBCV3 (07005) is refused as an option already, so it needs nothing.
- Worktree is detached at a scratch commit of T1051's diff; the patch is the diff to it.

## Time

- 2026-12-29 09:22-09:34

## Result

Not compiled, not run (only rustfmt as a parse check, javac of the runtime, precheck text). Patch ~/.cobaltite/patches/batch294/t1053.patch, applies on t1051.patch. Left: cargo check, `-p cobaltite-interp --test sql` (also with ODBC), `-p cobaltite-java`, compile cases `sql-ansi92-mf`, `sql-immediate-mf` and `a_fetch_of_open_esql_which_gets_null_...`, `-p cobaltite-rules`; then commit.

- With ANSI92ENTRY: second OPEN -19516/07005, FETCH of a cursor not open -19519/24000 (answers and ODBC). FETCH of a NULL without an indicator 0 or -19425, 22002, SQLWARN2. EXECUTE IMMEDIATE with rows +1. SQLERRMC of -19516 "Cursor is duplicated" (it was blank).
- Compiled programs refuse the FETCH of such a NULL: they cannot mark the host variable, whose value no page tells.
- OES-025 to 027 are `refused` by the decision, with a test.
- Affected: docs/using/input/openesql.md, "Errors of cursors, NULL and EXECUTE IMMEDIATE" (en, zh, ja).
- Open: FETCH and CLOSE of a cursor not open without ANSI92ENTRY stay refused (no page); SELECT INTO of a NULL without an indicator too.

## Notes for others
