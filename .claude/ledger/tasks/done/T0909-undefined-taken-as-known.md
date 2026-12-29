---
id: T0909
title: Values the pages call undefined which we give without a word (HOSTFD, SQLERRD(3), INTO targets), and two hard links to one file
short: 手册说未定义却给了值
state: merged
commits: [d01eac4a6, 7bbbf22be, 685eb6b99, d876ccd1f, c50e306e1, 99ca27a8b]
worktree: ../koopa-rs-t0909-undefined
branch: t0909-undefined
priority: high
owner: docs-writer
depends: [T0873, T0670]
claims: [crates/cobaltite-rules/unspecified/sql.toml, SQLERRD in sql.rs of cobaltite-description and CobolSql.java (T0911 has them too: only the rows below), crates/cobaltite-plsql, crates/cobaltite-rules/src/options.rs and directives/MF.toml: INTLEVEL, crates/cobaltite-native, crates/cobaltite-llvm, unknown.rs and undefined.rs and hostfd.rs of crates/cobaltite-ir, crates/cobaltite-runtime/src/undefined.rs, crates/cobaltite-rules/unspecified/files.toml: UFI041]
size: M
estimate_h: 4
actual_min: 284
progress: 100
updated: 2026-12-29 12:48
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
- 2026-12-29 07:35 → 2026-12-29 07:41 docs-writer: 6 min (no machine)

## Log
- 2026-12-29 07:41 docs-writer: Review 2, points 1 to 5 and the minor ones written in the worktree on 99ca27a8b, NOT compiled, NOT tested, NOT committed; patch: /tmp/claude-1000/s/124976812947/scratchpad/t0909/t0909-review2.patch.
  - 1: `after_into` goes by a mark which only SELECT INTO and EXECUTE IMMEDIATE INTO without a row set (`no_row`), not by SQL%ROWCOUNT. Three cases in `variables_of_into_undefined_7_2`, PLS-112.
  - 2: `is_block` looks at what is executed (run, Java). Case in `rows_processed_after_a_failure_are_undefined_8_9_usq118`, and with a database.
  - 3: CREATE TABLE ... AS SELECT: Oracle test by run and Java. "The database, which did not tell" is gone: the one place found is a FETCH of host tables of a closed cursor with USQ077 accepted, no table operation, so USQ118. Both in `rows_processed_which_the_database_does_not_tell_8_9_usq118`.
  - 4: row and tested example in sql.md (en, zh, ja), `the_example_of_sqlerrd3_after_a_definition_statement_8_9`. 5: UKC-053 is `unsettled`.
  - `rows` of an answer with an error count (`rows_of_an_answer_before_its_error_7_6_8_9`, PCR-090). README: only EXECUTE IMMEDIATE, corrected in 8.1.5; the static form is our conclusion.
  - ROWID of CURRENT OF: taken off before an error (`rows_before_an_error_with_current_of_5_12_7_6`). A successful FETCH of two rows or more is broken in Rust and Java by reading: PCR-094, `defect`, needs a task.
  - To run: plsql `sessions`; interp and java `sql`; cli `guide_sqlerrd`, `compile`; rules; precheck; the whole Oracle suite.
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
- 2026-12-29 12:48 PM: closed, in main with f97f0d338. Left: hard links (FBR-051, two runs lose a change) (now in found.md).

## Result

- Also stops now: a handler of NO_DATA_FOUND which reads the INTO target whose subscript raised it (UPL002; interpreters.md, second example). Only a SELECT INTO without a row keeps its variables.
- Another result than on main, which goes on: FETCH and SELECT INTO of host tables put the rows before an error into the tables and SQLERRD(3); ORA-01405 no longer stops at the statement but at the look; SQLERRD(3) is 0 after definition statements, LOCK TABLE and SET TRANSACTION.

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

## Review 2 (RETURN)

T0909 review 2 of 99ca27a8b: RETURN. Five must-fix points, all small. The merge is clean.
Everything here comes from reading the code. I built and ran nothing.

The "Review 1" section of the task file has the author's report, not the 9 findings. I took the points from the Log (05:58) and returns.tsv:87. Please put the findings back.

MUST FIX (paths under /home/demo/Workspaces/koopa-rs-t0909-undefined)
1. crates/cobaltite-plsql/src/run.rs:11732 (`after_into`): an undefined value is taken as known.
   - `after_into` also serves FETCH, but FETCH never sets `self.rowcount`. A 0 left by an earlier statement therefore passes as "SELECT INTO without a row".
   - Input: `UPDATE T SET S='x' WHERE 1=0; FETCH K INTO V, C(IDX(9));` where IDX has no element 9, handler `WHEN NO_DATA_FOUND THEN NULL`, then read V.
   - V has the new row's value and there is no UPL002. Limit the exception to SELECT INTO and EXECUTE IMMEDIATE INTO, and add this case.
2. crates/cobaltite-description/src/sql.rs:6252-6260 and CobolSql.java `oracleCount`: regression of d876ccd1f.
   - `is_block` looks at `s.text`, which is "EXECUTE S USING :TAB", so a prepared PL/SQL block with a host table counts as a table operation.
   - Input: `PREPARE S FROM 'BEGIN P(:A); END;'`, `EXECUTE S USING :TAB`, the block raises, then a look at SQLERRD(3), with a database.
   - It now says "the database, which did not tell the rows before that of the error", has no code, and `USQ118=unguaranteed` no longer helps. At 685eb6b99 it was USQ118, as row PCR-050 says ("a block, dynamic SQL").
   - With answers it wrongly asks for `row-count`; that part is older ("missed before"). Decide by `seen.executes`.
3. Two refusals have no test at their place, in Rust or Java (sql.rs:6241 and 6257, CobolSql.java:11547 and 11559).
   - They are "the library of the database, which does not tell" (CREATE TABLE AS SELECT with a database) and "the database, which did not tell".
   - The tests reach only the "has no `row-count`" texts. PCR-084 claims the database case, but its test uses answers only.
   - Add an Oracle test for the first, by run and Java. After point 2, test the second or make it an internal error.
4. docs/using/input/sql.md, table "A version without this check has / Now" (zh and ja too): one changed result is missing.
   - After CREATE, ALTER, DROP, GRANT, LOCK TABLE and SET TRANSACTION the field had the value of the statement before; now it is 0.
   - Only the compatibility note says so. Add the line with a tested example.
5. design/cases/unknown-contents.tsv, UKC-053 (no HOSTFD, the rest is spaces) is `ok`, while its own page says undefined.
   - design/README.md:43 forbids that, and `run.files.rest-of-area` is still `open`. Make it `unsettled` or `defect`.

THE POINTS OF REVIEW 1, as far as the Log names them
- Met: NO_DATA_FOUND keeps the value (except point 1), 8-13 cited, ORA-01405 ends at the look, the warning is described, web searches recorded.
- MOVE of SQLERRD(3) carries the mark in run, compiled and Java, each with a test.
- Rows before an error of host tables: run and Java have an Oracle test; compiled is only `read` (PCR-087).
- "Who is affected": met except point 4.

MERGE c50e306e1
- I compared added lines of both parents, `fn` names in the 58 conflicting files, and row ids of design/cases and the inventory.
- Nothing is lost. Three `fn` names are gone, each removed on purpose by one side. Lines that differ are totals, lists of codes and option hashes.
- Unspecified.java has 3 rows for every code of the rule files. The texts of USQ118, USQ119 and UPL002 agree with the TOML.

CREATE TABLE ... AS SELECT WITH A DATABASE: in line with design.md, no level needed
- The levels are for behaviour no manual settles. Here the README settles it (bug 414298, listed as corrected in 8.1.5: the processed rows count), and only our client cannot get the number.
- That falls under "cannot do something exactly, says so". A 0 at `unguaranteed` would be a value known to be wrong.
- Minor: the README speaks only of EXECUTE IMMEDIATE with a host variable. Say that the static form is our conclusion, and that releases before 8.1.5 did not update the field.

NEW REFUSALS AND "AFFECTED"
- USQ118, USQ119, UPL002 and UFI041 are tested at the default and at another level, at their places.
- The Result also leaves out what gives another result now: FETCH and SELECT INTO of host tables fill the rows before an error, and ORA-01405 no longer stops at the statement.

OTHER BRANCHES (no code is used twice: T0911 has USQ115, 116, 117, 121)
- T0911, same feature written twice: `before_error` there, `stopped_at` here, in the same functions. 13 files conflict. Keep one.
- T0911, contradiction: an answer with `rows` and a negative `sqlcode` counts its rows there (`errors_in_a_row_of_host_tables_7_6_8_6`). Here SQLERRD(3) is not known without `row-count`. The PM should choose; T0911's rule needs less from the user.
- T0911 also has a comment that the field "stays as it is" after other errors, which USQ118 replaces.
- T0933: PREPARE there executes a definition statement. `oracle_count` here gives 0 after every PREPARE, so PREPARE of CREATE TABLE AS SELECT or CREATE MATERIALIZED VIEW would give 0 without a word. The merge needs a case. Only sql.rs conflicts.

MINOR
- to_database.rs, FETCH: `stopped_at` returns before the ROWID of a CURRENT OF cursor is taken off. With a host table and one row before the error, the run would end with "a row of ... has 2 values". Java has the same order. A successful FETCH of two or more rows looks broken there already.
- Doubt: SELECT INTO host tables from a missing table (ORA-00942) gives SQLERRD(3) = 0 as known. No row caused that error, so 8-9 may call it undefined.

NOT CHECKED
- Reported test counts, which I did not repeat. Since d876ccd1f only one Oracle test was run, although the paths of FETCH and SELECT INTO changed: the batch needs the whole Oracle suite.
- The manual pages themselves, except the README of 10.1 and 11.1. HOSTFD and INTLEVEL only by diff. zh and ja by reading parts, not line by line.

FOR cases.md
- An exception decided by a state left behind (SQL%ROWCOUNT, the last code): run a statement before it that leaves that value, and try each statement that shares the function.
- "Is it a block or a table operation" decided by the statement text: try it as EXECUTE of a prepared text too.
- A message with one text for a database and one for answers: each needs a test.

### Decisions (PM, 2026-12-29)

- "Review 1" above is the author's report by mistake; the nine points are in the Log of 05:58 and in returns.tsv.
- An answer with `rows` and a negative `sqlcode` counts its rows (the rule of T0911); `row-count` in the answer goes before it.
- `before_error` (T0911) and `stopped_at` (here) are one feature: the one of this branch stays unless T0911's does more; the author of the branch merged second removes the other.
- CREATE TABLE ... AS SELECT with a database: refused at every level, as the README settles the value and our client cannot get it.

## Review 3 (RETURN)

T0909 follow-up (uncommitted diff on 99ca27a8b), by reading only. I compiled and ran nothing.
**Verdict: RETURN for one point in the guide.** I found no bug in the code; the five points are met.

**Must-fix**
1. The effect of UPL002 after NO_DATA_FOUND from a subscript is not in the guide. The files are docs/using/input/interpreters.md:127, docs/zh/...:97 and docs/ja/...:98.
   - They still say that only "another exception" leaves the INTO variable undefined. Only design/plsql-interpreter.md and PLS-112 tell the new rule.
   - Input: `FETCH C INTO T(IDX(9))`, or SELECT INTO / EXECUTE IMMEDIATE INTO with such a subscript; the handler of NO_DATA_FOUND then reads the target. The block now ends with UPL002.
   - Add in en, zh and ja: only a SELECT INTO without a row keeps the values; who is affected, old and new result, what to do; a tested example. Name it under "Affected" too.

**Checked, in order**
- Five points: met. The refusal for a prepared block has tests at the default and at `unguaranteed`.
- `no_row` (run.rs:10032, 10547, 11735): set only at the two places without a first row and taken by each `after_into`, so it cannot go stale. The FETCH test would fail with the old code.
- An answer inside a block: a positive `sqlcode` such as 100 is refused. `-1403` counts as an error, so the target is undefined.
- Closed cursor with USQ077 accepted: now USQ118, the same in Rust and Java.
- `rows` / `row-count` with a negative sqlcode: as the PM decided, the same in Rust and Java, tested for SELECT INTO and FETCH.
- ROWID after an error: the last row before the error, the same order in Rust and Java.

**Minor**
1. PCR-091 gives as its reason that no row of a table operation caused the error. By `stopped_at`, SELECT INTO host tables from a missing table (ORA-00942), or FETCH of a FOR UPDATE cursor ended by COMMIT, still gives a known count. PM: one rule for both, or state the difference.
2. docs/using/input/sql.md (en, zh, ja): "Not after an error of ... FETCH ... with host tables" does not name the closed cursor (USQ118).
3. The same page says releases before 8.1.5 did not update the field after CREATE TABLE ... AS SELECT. `oracle_count` ignores the release and gives `row-count` for all. Say so, or handle it.
4. `has_rows_before` in variables.rs (FETCH of a cursor variable) has no test with an answer that has `rows` and a negative sqlcode.
5. CURRENT OF takes the last row after an error, but the first after success: settle in T1028.

**Before the commit**: run the related tests in run, compiled and Java, and both new Oracle tests (`rows_processed_which_the_database_does_not_tell_8_9_usq118`, `rows_before_an_error_with_current_of_5_12_7_6`). They are `#[ignore]`, so a normal run does not show them. After changing the guide, run `docs_contents` and `manual_pages`.

### PM, 2026-12-29

PCR-091 and ORA-00942: the difference is stated (no row processed there, so 0 is known). Releases before 8.1.5: the docs say that the field is given for all releases. With the guide corrected no further review is needed.

### Points of review 3 (docs-writer, 2026-12-29 07:41 → 07:48, 7 min)

Written, nothing compiled: guide and tested example (guide_sqlerrd.rs), closed cursor and every release in sql.md, PCR-091 with a case ORA-00942 in the Oracle test, `has_rows_before` of a cursor variable (cursor_variables_of_pro_cobol). Patch of the whole on 99ca27a8b: /tmp/claude-1000/s/124976812947/scratchpad/t0909/t0909-review3.patch. To run besides the list of review 3: cli `guide_sqlerrd`, interp and java `sql`.
