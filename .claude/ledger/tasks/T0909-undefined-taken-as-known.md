---
id: T0909
title: Values the pages call undefined which we give without a word (HOSTFD, SQLERRD(3), INTO targets), and two hard links to one file
short: 手册说未定义却给了值
state: running
worktree: ../koopa-rs-t0909-undefined
branch: t0909-undefined
priority: high
owner: docs-writer
depends: [T0873, T0670]
claims: [crates/cobaltite-rules/unspecified/sql.toml, SQLERRD in sql.rs of cobaltite-description and CobolSql.java (T0911 has them too: only the rows below), crates/cobaltite-plsql, crates/cobaltite-rules/src/options.rs and directives/MF.toml: INTLEVEL]
size: M
estimate_h: 4
actual_min: 30
progress: 70
updated: 2026-12-29 03:03
---

## Brief

From the review of T0873 (its task file, "Review 1", points 1, 2, 3, 5), each with its page:

1. HOSTFD: the rest of the record area after a shorter record is filled with spaces; the page says undefined. The same rule as `run.files.rest-of-area`.
2. SQLERRD(3) keeps its value after a failed statement; undefined, except for an error in a table operation (Guide 10.2, 8-9). Compare the refusal USQ035.
3. Targets of SELECT INTO after NO_DATA_FOUND and TOO_MANY_ROWS in the interpreter: undefined (LR 23, 7-2); measured at Oracle Database Free: a registered point with `measured`.
4. Two hard links to one indexed file (two runs, or two SELECTs) open side by side and lose changes; a symbolic link gives 9/065. One file by device and inode where the system tells them. The data files of OpenTP1 too (T0670 tells it as a limit).

1 to 3 by the policy for points no manual settles (design/unspecified-behaviour.md): run, compiled and Java the same.

## Cases

SQLERRD(3), Pro*COBOL Programmer's Guide 10.2, 8-9 (run, compiled, Java):

| # | Situation | Expected |
| --- | --- | --- |
| 1 | a statement fails (DML, SELECT INTO, COMMIT, DDL, block, dynamic); the program looks at SQLERRD(3) | ends at the look, USQ118; `unguaranteed`: 0 with a warning |
| 2 | the same, the look comes after the next statement which ends well | its rows |
| 3 | the same, a copy of the SQLCA is looked at | ends at the look |
| 4 | table operation fails, the answer has `row-count` / has none | the rows / ends, the answer needs it |
| 5 | CALL, CREATE TABLE AS SELECT, EXPLAIN PLAN end well | USQ119, as 1 |
| 6 | other definition statements, LOCK, SET, GRANT | 0 (process no rows) |
| 7 | a compiled program reads SQLERRD(3) in 1 or 5 | stops at the statement, exit 3 |
| 8 | a compiled program reads another field, or only sets SQLERRD(3) | goes on |

INTO targets (LR 23, 7-2, 14-157), planned as UPL002, `measured` as-left:

| # | Situation | Expected |
| --- | --- | --- |
| 9 | SELECT INTO with NO_DATA_FOUND, TOO_MANY_ROWS or another exception; the target is read before it is assigned | refused at the read; `measured`: as left |
| 10 | the same, the target is assigned first, or never read | goes on |
| 11 | FETCH INTO, EXECUTE IMMEDIATE INTO, RETURNING INTO of no row, BULK COLLECT | as 9, by the page of each |
| 12 | the target is a record, a field, an element, a host variable | as 9 |

INTLEVEL: row RAD-044 of design/cases. FORALL (PLS-107, PLS-028) is dropped here: it is number 5 of T0907 (PM).

## Time
- 2026-12-29 02:23 → 2026-12-29 02:29 docs-writer: 6 min
- 2026-12-29 02:35 → 2026-12-29 02:49 docs-writer: 14 min (no machine after)
- 2026-12-29 02:53 → 2026-12-29 03:03 docs-writer: 10 min (no machine)

## Log
- 2026-12-29 03:03 docs-writer: all three parts written in the worktree (tests, points, docs in three languages, design rows), NOT compiled since the last run of part 1, NOT committed. INTLEVEL: warning PRT003 from 2.2 Update 2 to 2.3 Update 2. INTO: point UPL002, `Value::Undefined` in cobaltite-plsql.
- Next, on a machine: T0889 first (lists, commit, merge into this branch); then Unspecified.java again (UPL002), check, tests of cobaltite-rules, -plsql, -description, -interp (sql), -semantics (options), -lint, -java (sql, unspecified), cobaltite-cli (compile, guide_sqlerrd); options_dump hashes of INTLEVEL if they changed; precheck. With Oracle: cases_of_plsql_by_oracle (both sets), the programs of apps/cobaltite-cli/tests/oracle which show SQLERRD(3) after a failure.
- To measure on Oracle Database Free, then as cases in sql.toml: FETCH, EXECUTE IMMEDIATE and a conversion error in the second target; a host variable of INTO after an exception.
- 2026-12-29 02:49 docs-writer: part 1, SQLERRD(3), is in the worktree, NOT committed (on top of 123b6d372). Run on the pool: interp sql 329 of 332, Java sql 361 of 364, compile 4 of 4; the three failures of each are corrected since (two tests which expected the old value, one of mine). Open: docs (en, zh, ja), inventory, evidence, design rows, the whole of these tests again.

## Result

## Added by the PM

Rows of the return of T0873: UKC-047 (HOSTFD), PCR-050 (SQLERRD(3)), FBR-051 (two hard links), PLS-107 with PLS-028 (FORALL with a missing element), RAD-044 (INTLEVEL without its warning: a directive, small). docs/using/input/interpreters.md:121 (zh:95, ja:96) states the INTO targets after TOO_MANY_ROWS as a fact. The two rows of files wait for T0859 and T0875, which change the same code.
