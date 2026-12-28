---
id: T0909
title: Values the pages call undefined which we give without a word (HOSTFD, SQLERRD(3), INTO targets), and two hard links to one file
short: 手册说未定义却给了值
state: review
commits: [d01eac4a6, 7bbbf22be, 685eb6b99, d876ccd1f, c50e306e1, 99ca27a8b]
worktree: ../koopa-rs-t0909-undefined
branch: t0909-undefined
priority: high
owner: docs-writer
depends: [T0873, T0670]
claims: [crates/cobaltite-rules/unspecified/sql.toml, SQLERRD in sql.rs of cobaltite-description and CobolSql.java (T0911 has them too: only the rows below), crates/cobaltite-plsql, crates/cobaltite-rules/src/options.rs and directives/MF.toml: INTLEVEL, crates/cobaltite-native, crates/cobaltite-llvm, unknown.rs and undefined.rs and hostfd.rs of crates/cobaltite-ir, crates/cobaltite-runtime/src/undefined.rs, crates/cobaltite-rules/unspecified/files.toml: UFI041]
size: M
estimate_h: 4
actual_min: 271
progress: 100
updated: 2026-12-29 07:29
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
| 7 | a compiled program reads SQLERRD(3) in 1 or 5 | ends at the look, as run, exit 3 |
| 8 | a compiled program reads another field, or only sets SQLERRD(3) | goes on |
| 8a | `IF SQLCODE = 0` around the look, and the statement fails (run, compiled) | goes on at the default |
| 8b | MOVE SQLCA or CALL USING SQLCA after the failure, no look | goes on |
| 8c | the same, a look in the copy or in the called program | ends there |
| 8d | DISPLAY SQLCA, IF SQLCA = ... after the failure | ends there |
| 8e | a new statement ends well, or the program sets the field, then a look | its value |

INTO targets (LR 23, 7-2, 14-157), planned as UPL002, `measured` as-left:

| # | Situation | Expected |
| --- | --- | --- |
| 9 | SELECT INTO with NO_DATA_FOUND, TOO_MANY_ROWS or another exception; the target is read before it is assigned | refused at the read; `measured`: as left |
| 10 | the same, the target is assigned first, or never read | goes on |
| 11 | FETCH INTO, EXECUTE IMMEDIATE INTO, RETURNING INTO of no row, BULK COLLECT | as 9, by the page of each |
| 12 | the target is a record, a field, an element, a host variable | as 9 |

HOSTFD, READ of a shorter record (HRLHLHPDFB02), UFI041:

| # | Situation | Expected |
| --- | --- | --- |
| 13 | the rest is looked at (item, record, condition) | ends, UFI041; `unguaranteed`: spaces with a warning |
| 14 | the record alone; the rest after a MOVE to it; READ of a whole record; READ INTO; a line file | goes on |
| 15 | UFI039 and UFI040 accepted, UFI041 not, and a statement which is not followed | refused before the run, as with the other two |

INTLEVEL: row RAD-044 of design/cases. FORALL (PLS-107, PLS-028) is dropped here: it is number 5 of T0907 (PM).

## Time
- 2026-12-29 02:23 → 2026-12-29 02:29 docs-writer: 6 min
- 2026-12-29 02:35 → 2026-12-29 02:49 docs-writer: 14 min (no machine after)
- 2026-12-29 02:53 → 2026-12-29 03:03 docs-writer: 10 min (no machine)
- 2026-12-29 03:04 → 2026-12-29 03:19 docs-writer: 15 min (no machine)

- 2026-12-29 03:31 → 2026-12-29 05:25 docs-writer: 114 min
- 2026-12-29 05:58 → 2026-12-29 07:29 docs-writer: 91 min

## Log
- 2026-12-29 07:28 docs-writer: precheck of 99ca27a8b against 3f53c385f ok, all steps. Oracle: only `rows_of_host_tables_before_an_error_7_6`, 1/1, run at d876ccd1f and again at c50e306e1. Folder on i-02ce7c4a7bf3fb690 removed.
- 2026-12-29 07:16 docs-writer: first precheck of c50e306e1 failed: clippy (`_` over Operation in statements.rs of cobaltite-java) and one compile test which expected ORA-01405 to end at the statement. Both corrected in 99ca27a8b.
- 2026-12-29 05:25 docs-writer: precheck.sh of 685eb6b99 on i-0cd464944c086fd77 ok. Folders on both machines removed.
- 2026-12-29 05:20 docs-writer: 685eb6b99. Whole Oracle suite on i-0cd464944c086fd77 (AL32UTF8 and JA16SJIS) at 7bbbf22be: 212 passed, 4 failed; all four pass at 685eb6b99 (run alone). Three showed SQLERRD(3) after an error or the kept value after CREATE TABLE; `connect_at_a_database_using_guid_8e024106` had PIC X(40) for a connect string which tools/oracle-pdb.sh can make longer.
- 2026-12-29 04:38 docs-writer: merged 247fa695b; d01eac4a6 and 7bbbf22be. Without a database: rules, plsql, description, lint, runtime, semantics, interp sql and mf_hostfd, java sql, mf_hostfd and unspecified, cli compile, guide_sqlerrd and two_runs. precheck.sh of 7bbbf22be on i-0cd464944c086fd77 ok (611 s). One commit for the three parts, as they share sql.rs, CobolSql.java, the registry and the docs. The whole Oracle suite runs.
- Measured on Oracle Database Free 23.26.4 (15 cases in cases/sql.toml): after TOO_MANY_ROWS of SELECT INTO and EXECUTE IMMEDIATE ... INTO a bind variable is as it was, a variable has the first row; the interpreter gave both the first row, corrected. RETURNING INTO gives a bind variable the first row too. A target after which another cannot take its value keeps the new value.
- 2026-12-29 03:31 docs-writer: decision on the rest without HOSTFD written (guide in three languages, design, UKC-053, tests in cases.rs and compile/rest-of-area-mf). Not compiled. Next: merge t0889-every-form (247fa695b), then the pool.
- 2026-12-29 03:19 docs-writer: decisions 1, 2 and 5 written, NOT compiled, NOT committed. Compiled programs follow SQLERRD(3) and host variables of a block (`cbl_some_not_known`, `can_arise`); UFI041; web search noted as to be done in docs/evidence. With the tests of the list below: interp and java `mf_hostfd`, cli `compile`, `guide_sqlerrd`, `two_runs record_areas`; Unspecified.java for UPL002 and UFI041.
- Open for the PM: compiled programs still stop at the statement for SQLSTATE, SQLWARN, SQLERRD(5), SQLERRM and ORACA if they look at them anywhere, the same flaw as SQLERRD(3) had. Without HOSTFD the rest of a shorter record is still spaces without a word (run.files.rest-of-area, evidence open).
- With T0911 the merge will meet in `tell`, `execute` and the comment on SQLERRD(3) of crates/cobaltite-description/src/sql.rs.
- 2026-12-29 03:03 docs-writer: all three parts written in the worktree (tests, points, docs in three languages, design rows), NOT compiled since the last run of part 1, NOT committed. INTLEVEL: warning PRT003 from 2.2 Update 2 to 2.3 Update 2. INTO: point UPL002, `Value::Undefined` in cobaltite-plsql.
- Next, on a machine: T0889 first (lists, commit, merge into this branch); then Unspecified.java again (UPL002), check, tests of cobaltite-rules, -plsql, -description, -interp (sql), -semantics (options), -lint, -java (sql, unspecified), cobaltite-cli (compile, guide_sqlerrd); options_dump hashes of INTLEVEL if they changed; precheck. With Oracle: cases_of_plsql_by_oracle (both sets), the programs of apps/cobaltite-cli/tests/oracle which show SQLERRD(3) after a failure.
- To measure on Oracle Database Free, then as cases in sql.toml: FETCH, EXECUTE IMMEDIATE and a conversion error in the second target; a host variable of INTO after an exception.
- 2026-12-29 02:49 docs-writer: part 1, SQLERRD(3), is in the worktree, NOT committed (on top of 123b6d372). Run on the pool: interp sql 329 of 332, Java sql 361 of 364, compile 4 of 4; the three failures of each are corrected since (two tests which expected the old value, one of mine). Open: docs (en, zh, ja), inventory, evidence, design rows, the whole of these tests again.

- 2026-12-29 05:58 Review 1: points 1 to 9 written, uncommitted in the worktree, not compiled and not tested (no machine yet).
  - 1: a SELECT INTO without a row leaves the old value (Example 12-3). A host variable and EXECUTE IMMEDIATE ... INTO are read the same way; the measurement agrees.
  - 2: 8-13 tests SQLERRD(3) after an error but tells no value, so USQ118 stays a point.
  - 3: FETCH and SELECT INTO of host tables give the rows before the error, run and Java; Oracle test `rows_of_host_tables_before_an_error_7_6`.
  - 4: MOVE of SQLERRD(3) by its own name carries the mark. A MOVE of the number from a copy of the SQLCA is still a look (guide, design).
  - 7: ORA-01405 ends at the look.
  - 9: the warning at `unguaranteed` stays one for each failed statement; the guide and PCR-089 say so. Counts are 451, UFI 26, USQ 83, UPL 2.
  - New: CREATE TABLE ... AS SELECT is no longer USQ119 (README of 10.1 and 11.1, bug 414298: the rows count). `row-count` gives them; with a database not known.
  - Left: `Unspecified.java` (COBALTITE_WRITE_UNSPECIFIED=1), compile, tests, Oracle, commit, precheck.

## Result

- After review 1: SELECT INTO without a row leaves its variable (Example 12-3), no point; FETCH and SELECT INTO of host tables give the rows before an error; ORA-01405 (USQ032) ends at the look; MOVE of SQLERRD(3) carries the mark; CREATE TABLE ... AS SELECT is no longer USQ119: `row-count` of the answer gives the rows, with a database not known, and no level accepts it.
- SQLERRD(3): USQ118 (after an error), USQ119 (CALL, CREATE MATERIALIZED VIEW ... AS SELECT, EXPLAIN PLAN); run, compiled and Java end where the program looks at it. Definition statements have 0, not the value before.
- INTO in PL/SQL: UPL002, `measured` as Oracle Database Free 23.26.4 leaves it (15 cases). An element of a host table after TOO_MANY_ROWS was not measured: refused at `measured` too.
- HOSTFD: UFI041. Without HOSTFD the rest of a shorter record stays spaces; the guide says that they are not guaranteed (UKC-053).
- INTLEVEL: warning PRT003.
- Programs which run on main and stop now, at the default: those which look at SQLERRD(3) after an error or after the statements of USQ119, a block of the interpreter which reads a target of INTO after an exception, a program with HOSTFD which reads after a shorter record. The guide tells what to set.
- Not here: FBR-051 (hard links, after T0859 and T0875), PLS-106 and PLS-107 (T0907), UKC-051 and the other fields of the SQLCA in compiled programs (T0939), the web search on the rest of the record area (no browser).

## Added by the PM

Rows of the return of T0873: UKC-047 (HOSTFD), PCR-050 (SQLERRD(3)), FBR-051 (two hard links), PLS-107 with PLS-028 (FORALL with a missing element), RAD-044 (INTLEVEL without its warning: a directive, small). docs/using/input/interpreters.md:121 (zh:95, ja:96) states the INTO targets after TOO_MANY_ROWS as a fact. The two rows of files wait for T0859 and T0875, which change the same code.

## Review 1 (RETURN)

T0909 review
Done: values the pages call undefined are now reported when a program uses them.
- **SQLERRD(3)**: USQ118 after an error; USQ119 after CALL, CREATE ... AS SELECT and EXPLAIN PLAN. The program ends where it looks at the field, the same in run, compiled and Java.
- **INTO targets in PL/SQL**: UPL002, interpreter only; Java does not have the interpreter.
- **HOSTFD**: UFI041 for what is after a shorter record. Without HOSTFD it stays spaces, and the guide says not to rely on them.
- **INTLEVEL**: warning PRT003.
Commits: d01eac4a6, 7bbbf22be, 685eb6b99 in t0909-undefined, on top of 247fa695b. The parts share files, so they are one commit, not one each.
Tests: precheck of 685eb6b99 against b0df4649a: ok (233 s); commit, text, check, clippy, rules, tests all ok. cli compile, guide_sqlerrd, oracle, two_runs 118/118; interp 352/352; java 375/375; rules 203/203; plsql 51/51.
Oracle: the whole suite at 7bbbf22be gave 212 passed, 4 failed. After 685eb6b99's changes the four passed when run singly; the whole suite was not repeated. All fixes were in tests:
- `a_name_for_the_table_of_insert_t0622` and the 96 programs with the database and in Java: six programs showed SQLERRD(3) after an error, or the old value after CREATE TABLE, which is now 0.
- `connect_at_a_database_using_guid_8e024106`: PIC X(40) was too short for the connect string; unrelated to this task.
Measured for UPL002 (15 new cases, Oracle Free 23.26.4): after TOO_MANY_ROWS a bind variable keeps its old value, a PL/SQL variable gets the first row. Our interpreter gave both the first row; corrected.
Stops programs that run on main, at the default: a look at SQLERRD(3) in the cases above, a read of an INTO target after an exception or after RETURNING INTO of no row, a read after a shorter record with HOSTFD. The guide says what to set.
Docs: guide, compatibility and unspecified-behaviour in en, zh, ja; design pages and rows; evidence and inventory.
Time: 114 min this session (159 in all), progress 100 %
Open: web search on the rest of the record area (no browser). An element of a host table after TOO_MANY_ROWS was not measured, so it is refused at `measured` too. Elsewhere: FBR-051 waits for T0859/T0875, PLS-106 and PLS-107 are in T0907, UKC-051 is in T0939.
Needs: review. Merging with T0911 will touch `tell`, `execute` and the SQLERRD(3) comment in crates/cobaltite-description/src/sql.rs. My folders on i-0a94cfdbb3aaaaa7b and i-0cd464944c086fd77 are removed.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0909-undefined-taken-as-known.md; worktree /home/demo/Workspaces/koopa-rs-t0909-undefined
