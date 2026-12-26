---
id: T0616
title: "OpenESQL binary host variables: level-49 VARBINARY, ROWID, non-ASCII bytes under Shift_JIS, LONG-VARBINARY levels and dialect, NULL before length"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.5
actual_min: 62
progress: 100
state: merged
worktree: ../koopa-rs-t0616-openesql-binary
branch: t0616-openesql-binary
depends: T0580
updated: 2026-12-26 14:58
commits: d8aa00e6c
claims: crates/cobaltite-description/src/sql.rs (host types), to_odbc.rs, Java CobolSql types
---

## Brief

Left open by T0580 (tasks/T0580-openesql-host-tables-rest.md, Result): an implicit level-49 group (not SQL TYPE) used as VARBINARY with a binary column, and the expansion of SQL TYPE ROWID. Find the OpenESQL pages (GUID-B5BE97B5, GUID-03F56450, tvg1742952540748 and the ROWID page), implement or refuse at the place with a test; Java equal or NOT_YET; docs en/zh/ja.

Also from the T0580 review (tasks/T0580-openesql-host-tables-rest.md, Review):
2. `only_ascii` (sql.rs:2062): with a source encoding such as Shift_JIS, VARBINARY and BINARY host variables with non-ASCII bytes are refused before ODBC would send their bytes as they are (also BINARY before T0580). Valid code refused: fix with a test.
3. LONG-VARBINARY parts are always level 03, even when declared at 05 or deeper.
4. The VARBINARY/LONG-VARBINARY expansion applies to every dialect; GUID-03F56450 says LONG-VARBINARY is OpenESQL only.
5. `param` reads the VARBINARY length before the NULL indicator, so a NULL with a garbage length is an error.

## Time
- 2026-12-26 10:35 → 11:06 procobol-engineer, 31 min
- 2026-12-26 11:27 → 2026-12-26 11:33 procobol-engineer, 6 min (review round, one session for both tasks)
- 2026-12-26 11:45 → 2026-12-26 11:51 procobol-engineer, 6 min (second review round, one session for both tasks)
- 2026-12-26 12:01 → 2026-12-26 12:09 procobol-engineer, 8 min (third review round, one session for both tasks; the split is an estimate)
- 2026-12-26 12:15 → 2026-12-26 12:17 procobol-engineer, 2 min (fourth review round)
- 2026-12-26 12:19 → 2026-12-26 12:20 procobol-engineer, 1 min (savepoint patch)
- 2026-12-26 14:33 → 2026-12-26 14:58 procobol-engineer, 8 of 25 min (EC2, one session for both tasks; the split is an estimate)

## Log

- 2026-12-26 pm: created from T0580's Open.
- 2026-12-26 10:35 procobol-engineer: started.
- 2026-12-26 11:20 procobol-engineer: code, tests and docs written, nothing compiled or run (box stopped). progress 80: what is left is the build, the tests and what they show.
- 2026-12-26 11:20 procobol-engineer: the time includes the first code of T0513, which was written in the same span; the two were not measured apart.
- 2026-12-26 11:42 procobol-engineer: review point 1 and the minor one done in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review.patch` (on top of T0513.patch). Nothing compiled or run.
- 2026-12-26 11:57 procobol-engineer: the type of the parameter decides (SQLDescribeParam); in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review2.patch`, on top of T0616-T0513-review.patch. Nothing compiled or run.
- 2026-12-26 12:12 procobol-engineer: both points of 12:00 written, with the point USQ113; in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review3.patch`, on top of T0616-T0513-review2.patch; the five patches apply in order to HEAD. Nothing compiled or run.
- 2026-12-26 12:17 procobol-engineer: the four points of 12:15 written; `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-review4.patch`, on top of T0616-T0513-review3.patch; the six patches apply in order to HEAD. Nothing compiled or run; blocked on EC2.
- 2026-12-26 12:20 procobol-engineer: T0616-savepoint-if-needed.patch rewritten after the fourth review; it applies on the worktree, which is unchanged (tree of review4.tree). Nothing compiled or run.
- 2026-12-26 14:37 procobol-engineer: first run. Compiles after one type error (cobaltite-ir/src/sql.rs:3329). Open questions, answered by errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237: describing a statement on a missing table gives 42P01; row A is kept after COMMIT; no 25P02 after `:VX IS NULL`. T0616-savepoint-if-needed.patch is not needed and not applied.
- 2026-12-26 14:58 procobol-engineer: fixed what failed (Result), committed d8aa00e6c, target/tmp deleted.

## Result

State: review. Commit d8aa00e6c (with T0513) in t0616-openesql-binary.
- Behaviour changed since the fourth review: in a source of another encoding than UTF-8 a level-49 group with bytes which are not ASCII goes to a binary column as its bytes; before, it was refused when its value was read. To a column of characters it is still refused, now after the type is asked for (crates/cobaltite-description/src/sql.rs:2389 and 4064, sql/to_odbc.rs:1682 to 1724). Test level_49_group_through_odbc_tvg1742952540748.
- Tests only: USQ113 is read from cobaltite_interp::reached(), as the interpreter takes the notices; the ROWID test displays the length through C; three page ids left manual_pages_exempt.tsv, as tests name them now.
- Tests on EC2: `cargo check --locked --workspace --tests` and with the features `odbc`: no warnings. tools/odbc-test.sh (PostgreSQL, psqlODBC): description 27/27, interp sql 58/58. Without a database: core lib, semantics model, description, graph, rules, ir, interp sql and micro_focus_defaults, cli json, input and graph, java sql and unspecified, all passed (1267 with the ODBC runs, 0 failed). Not run: golden, NIST, the rest of the workspace, Oracle.
- docs/unspecified-inventory.tsv: the line numbers of its places are not brought up to date, as they shift again at the merge.

Earlier states of this section, before EC2:

State: blocked, needs EC2. Nothing is compiled or tested yet.
- Patch: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616.patch` (24 files, from 70a5b4c28). It applies to HEAD (checked with `git apply --cached`).
- Done:
  - A group of two items at level 49 takes a binary column (tvg1742952540748). It is sent as VARCHAR; bytes which are no text are the new point USQ110.
  - BINARY, VARBINARY and LONG-VARBINARY are sent as their bytes under Shift_JIS too, and a NULL no longer reads the length.
  - LONG-VARBINARY parts are at level 49 below level 03; the expansion depends on the precompiler (GUID-03F56450, GUID-B5BE97B5).
  - ROWID is expanded for Micro Focus, and refused with OpenESQL (rno1742952542912, eqd1742952542107).
- Review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review.patch`, to be applied after T0513.patch (the three apply in order to HEAD):
  - A level-49 group whose bytes are no text goes as SQL_VARBINARY from USING of EXECUTE and OPEN, and with ALLOWNULLCHAR. USQ110 is left only for another static statement; its message names dynamic SQL, ALLOWNULLCHAR and SQL TYPE (tvg1742952540748). Test for each: `level_49_group_through_odbc_tvg1742952540748`. ALLOWNULLCHAR is tested with kind = "db2" against PostgreSQL, as kind = "postgresql" refuses ALLOWNULLCHAR before.
  - Docs: which items VARBINARY makes for dialect MF without a precompiler, and for others.
  - Open: bytes which are text still go as VARCHAR in dynamic SQL, as the type of the column is not asked for.
- Refusals and their tests:
  - USQ110: `level_49_group_through_odbc_tvg1742952540748` (default and unguaranteed), `level_49_group_of_openesql_tvg1742952540748` (registry).
  - ROWID, both places (declaration with OpenESQL, use as a host variable): `rowid_of_db2_ecm_rno1742952542912_eqd1742952542107`.
- Counts after this patch: 384 points, 638 inventory rows.
- Java: the same rules, but the ODBC test is in NOT_YET (T0514).
- Files outside the claims: cobaltite-semantics (build.rs, tests/model.rs), cobaltite-ir/src/sql.rs, the registry of cobaltite-rules, tests, docs.
- Second review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review2.patch`, after T0616-T0513-review.patch (the four apply in order to HEAD and give review2.tree):
  - `Executing::param` and `is_binary_param` (to_odbc.rs), `Odbc::described_params_of` (driver.rs, prepares a static statement for the question only): a level-49 group goes as SQL_VARBINARY to a binary parameter from EXECUTE, OPEN and with ALLOWNULLCHAR, as VARCHAR to another one. Asked for any text with servers other than PostgreSQL; with PostgreSQL only for a backslash or bytes which are not ASCII.
  - A static statement into a binary column is USQ110. A type which is not known (the driver has an error, or kind = "mysql") refuses a backslash and bytes which are not ASCII, not a point of the registry.
  - Test `level_49_text_into_binary_columns_through_odbc_tvg1742952540748`: `\x4142`, `a\134b`, UTF-8 and ASCII into BYTEA and VARCHAR, read back; USQ110 at default and unguaranteed; both ways of not known.
  - Open: ASCII text of unknown type goes as VARCHAR to a server other than PostgreSQL, not checked. On EC2: whether PostgreSQL takes the ASCII text sent as SQL_VARCHAR into BYTEA.
- Third review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review3.patch` (replaces what is said above of a type which is not known, and the counts):
  - An error which PostgreSQL has for the statement when the type is asked for is the answer to the statement (`from_odbc`, `asked`; `is_error_of_statement` in sql/odbc.rs leaves out SQLSTATE of HY, IM and 07): SQLCODE, SQLSTATE and WHENEVER as on main. The statement is not executed after it. Several sets of host tables: USQ087, as on main. Test `errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237` (42P01, 25P02, host tables).
  - A static statement without ALLOWNULLCHAR sends VARCHAR where the type is not known, with every server. Dynamic SQL and ALLOWNULLCHAR: USQ113, refused by default and at measured, `varchar` at unguaranteed. Test `level_49_text_of_unknown_type_through_odbc_usq113_xmk1742952487196` (INSERT, WHERE, EXECUTE, OPEN, ALLOWNULLCHAR). Search record in docs/evidence/sql.md.
  - Counts: 386 points, 640 inventory rows.
  - To see on EC2: which SQLSTATE psqlODBC gives when describing fails (with HY000 a static statement goes on as text and a dynamic one is USQ113); whether Protocol=7.4-0 gives 25P02 in the test; whether a level-49 group with OCCURS is taken as a host table there.
  - Open: with other servers an error at the description is only "not known", so that dynamic SQL into a missing table is USQ113 there and not its SQLCODE.
- Fourth review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-review4.patch` (tree in review4.tree):
  - unspecified_sql.rs: 80 codes. A search of the tests of rules, java and cli found no other count of this kind.
  - `is_error_of_statement(records, is_postgresql)` (sql/odbc.rs): class 08, 42S02 and 42S22 are the error of the statement with every server which is asked (kind = "mysql" is not); 42P18 is "not known". Unit test `errors_of_a_statement_which_is_described_hqm1742952528237`. This replaces the Open of the third round on other servers for these states.
  - `errors_of_the_server_for_level_49_text_through_odbc_hqm1742952528237` has a row before the error which is there after COMMIT (default Protocol), `:VX IS NULL` after a change, compared with 'ABCDEF', and kind = "db2" with 42P01.
  - Read: the page of psqlODBC (Advanced Options, web.archive.org copy of odbc.postgresql.org/docs/config.html): PROTOCOL=7.4-(0|1|2), "default value is Statement (it is Transaction for servers before 8.0)". It does not say whether that covers SQLPrepare and SQLDescribeParam.
  - Not in the worktree: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-savepoint-if-needed.patch` (after T0616-review4.patch). Apply it if the test shows "+0000" for the kept row with the default Protocol, or 25P02 after `:VX IS NULL`.
    - A savepoint around the question, with PostgreSQL and without autocommit. After it an error of class 42 but 42P18 is had from the execution, with the text as VARCHAR, so that the driver rolls back as its setting says. Other classes stay the answer, without an execution, so with 7.4-0 and 7.4-1 their transaction is kept.
    - An error of ROLLBACK TO or RELEASE ends the run with a message (`Untold::Broken`), a lost connection (08xxx) is the SQLCODE.
    - Tests in it: the kept row with Protocol=7.4-0 and 7.4-1, the same for `\x4142` and Japanese text as for 'ABCDEF'; unit test of the class.
    - To check on EC2: that psqlODBC's own savepoint for each statement does not release ours. If it does, or if it rolls back the whole transaction by itself at the question with 7.4-1, the run ends with "the driver has an error for ROLLBACK TO SAVEPOINT cobaltite_describe" (or for RELEASE), most likely 3B001 or 25P01.
- EC2 commands, in order (all six patches are in the worktree, uncommitted; commit one after the other from the tree ids in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/t0616.tree, t0513.tree, review.tree, review2.tree, review3.tree and review4.tree, or from the patches):
  1. `ec2.sh t0616-openesql-binary 'cargo check --locked --workspace --tests'`
  2. `ec2.sh t0616-openesql-binary 'cargo check --locked --tests -p cobaltite-description -p cobaltite-interp --features cobaltite-description/odbc,cobaltite-interp/odbc'`
  3. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-semantics --test model; cargo test --locked --no-fail-fast -p cobaltite-description --lib; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test micro_focus_defaults'`
  4. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
  5. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-core --lib; cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-ir; cargo test --locked --no-fail-fast -p cobaltite-cli --test json --test input --test graph'`
  6. `ec2.sh t0616-openesql-binary 'bash tools/odbc-test.sh --no-fail-fast'` (PostgreSQL and psqlODBC)
  Filter with `test result|FAILED|panicked|error:|overflow|signal`.

## Notes for others
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0616-openesql-binary, code first without the box (batch 281).
- 2026-12-26 11:20 procobol-engineer: sql.rs is changed at the host types, `data_bytes` and the values; expect a small conflict with the agent of the Oracle block binds.
- 2026-12-26 11:22 pm: written; sent to the OpenESQL reviewer.

## Review

- 2026-12-26 11:27 reviewer (read only, nothing compiled): **MUST-FIX**, one point; the rest is in order.
  1. USQ110 (to_odbc.rs `param`, ~1563; sql.toml; docs/evidence/sql.md): "no page says" is not the whole page. tvg1742952540748 lists, right after the three forms, what "enable[s] you to insert data into BINARY, VARBINARY or LONG-VARBINARY columns": dynamic SQL statements, ALLOWNULLCHAR, SQL TYPE host variables, .NET Byte. So static SQL without ALLOWNULLCHAR is rightly refused, but `varbin-field3` in USING of EXECUTE, or with ALLOWNULLCHAR, is named as working and is refused all the same, with a text that denies it. Scenario: PREPARE 'INSERT INTO T VALUES (?)', EXECUTE USING :VARBIN-FIELD3 with X'41FF' (reachable with PostgreSQL). Either bind it as bytes in these two cases, or say in `searched`, message, evidence and docs (three languages) why the list does not settle how it is bound; a test for EXECUTE USING either way.
  - Checked, no finding: ROWID (rno1742952542912 "Valid for DB2 ECM but only for DB2 for z/OS servers", eqd1742952542107) justifies the refusal; LONG-VARBINARY "OpenESQL only"; NULL without the length; text of a level-49 group which is not ASCII under Shift_JIS was refused before too (`only_ascii`), so no regression.
  - Minor: the docs say VARBINARY makes the OpenESQL items "only with OpenESQL"; the code also does so for dialect MF without a given precompiler, and other dialects now get the Db2 items (SC27-8845-02, Table 61). Write both down.
- 2026-12-26 11:27 pm: MUST-FIX sent back; AUTOCOMMIT stays as set, refusals after a call say what stays; passwords masked everywhere.
- 2026-12-26 11:42 pm: fixes written; sent to re-review.
- 2026-12-26 11:44 reviewer, re-review of T0616-T0513-review.patch (by reading): USQ110 is narrowed as asked, with a test for each way. **MUST-FIX**, the author's open point: bytes of a level-49 group which happen to be text go as SQL_VARCHAR also into a binary column (to_odbc.rs `param`), and PostgreSQL then reads the text as the input form of BYTEA:
  - `\x4142` (6 bytes) is stored as X'4142'; `a\134b` as 3 bytes; two backslashes as one: SQLCODE 0, another value. `C:\DIR` is an error instead of the data. UTF-8 which is not ASCII is converted to the character set of the server where that differs.
  - So one program stores some rows by their bytes and others by their text, against "OpenESQL does not perform data conversion" (tvg1742952540748).
  - Way: `described_params` (SQLDescribeParam, driver.rs, used by DESCRIBE) tells the type of each parameter of the prepared statement: a binary one gets SQL_VARBINARY whatever the bytes are, another one VARCHAR. Where the driver does not tell it, and in a static statement or with ALLOWNULLCHAR, refuse a group with a backslash or with bytes which are not ASCII unless the type is known, or ask there too.
  - Test: EXECUTE USING with `\x4142` and `a\134b` into BYTEA, read back with ENCODE, and the same group into a VARCHAR column.
  - Basis: the input form of bytea of the PostgreSQL documentation, and that psqlODBC leaves the type of a SQL_VARCHAR parameter to the server. The latter is not seen here; if it sent varchar, the INSERT would be an error, which is wrong too. The test above tells which.
- 2026-12-26 11:45 pm: 1 MUST-FIX each sent back (bytes as text in dynamic SQL; password forms and graph).
- 2026-12-26 11:58 pm: fixes written; re-review.
- 2026-12-26 12:00 reviewer, re-review of T0616-T0513-review2.patch (by reading, nothing compiled or run): the points of 11:44 are done. SQLDescribeParam decides, for EXECUTE, OPEN, static statements and ALLOWNULLCHAR, at the connection of the cursor for a positioned one. **MUST-FIX**, valid programs which ran on main now stop where the type is not known (to_odbc.rs, `param`, `Err(why) if !is_same`):
  1. The driver answers the question with an SQL error. PostgreSQL, level-49 group with Japanese text or a backslash, INSERT into a missing table (or in an aborted transaction): main gave the program its SQLCODE; now the run ends, and the new test fixes that (SQLSTATE 42P01). WHENEVER SQLERROR is never reached, while the same statement with PIC X or with ASCII text reaches it. An error of the SQL itself has to become the SQLCODE of the statement.
  2. kind = "mysql": every level-49 VARCHAR with Japanese text or a backslash is refused, static INSERT and WHERE too. That is the documented VARCHAR form (xmk1742952487196). The same happens with other servers for types which is_binary_type does not know (from general knowledge, not looked up here: Db2 GRAPHIC and VARGRAPHIC, -95 to -97), and where the driver cannot describe a statement.
  - Way for 2: in a static statement without ALLOWNULLCHAR send the text as VARCHAR, as on main: the page does not let such a statement put data into binary columns anyway. For dynamic SQL and ALLOWNULLCHAR the value could be stored differently, so refusing is defensible, but then as a registered point, so that a level can accept it (decision of the PM).
  - Cost: asked at most once for each execution, only for a level-49 group which is not NULL. PostgreSQL: only for bytes which are not ASCII or have a backslash. SQL Server and Db2: for every such text, so one more prepare and describe at each execution of a static statement.
  - OUT parameters with kind = "mysql": only the new CALL, main has none. The reason is sound, and it is refused before the procedure runs, with a test for VG and NAME.
  - Counts 385 / 639; en, zh and ja agree; no compile error seen.
- 2026-12-26 12:00 pm: re-review 2: MUST-FIX (see Review); back to the author.
- 2026-12-26 12:00 pm: decided: an unknown parameter type with kind mysql is refused only for dynamic SQL and ALLOWNULLCHAR, as a registered point; static SQL without ALLOWNULLCHAR sends VARCHAR as on main.
- 2026-12-26 12:13 pm: fixes written; third review started.
- 2026-12-26 12:15 reviewer, re-review of T0616-T0513-review3.patch (by reading, nothing compiled or run): both points of 12:00 are done in the code. **MUST-FIX**, small:
  1. A test which fails: crates/cobaltite-rules/tests/unspecified_sql.rs:29 still has `assert_eq!(codes.len(), 79)`; with USQ113 there are 80 (9 ORACLE, 37 MF, 1 IBM, 33 SQL). The other counts are right (386 points, 640 rows, 1158 rows in Unspecified.java).
  2. Test missing for changes made before the error. Main: INSERT of row A, then the level-49 INSERT into a missing table fails at the execution, and psqlODBC by default rolls back that statement only, so that COMMIT keeps A. Now the error comes from SQLPrepare/SQLDescribeParam. If the driver sets no savepoint there, the transaction has failed, and COMMIT drops A without an error. Not known by reading. Add to errors_of_the_server_...: INSERT A, the failing INSERT with Japanese text, COMMIT, COUNT of A = 1, with the default Protocol. The tests now only roll back after the error. If A is lost, the question needs a savepoint of its own.
  - SQLCODE: the same as on main. Both ways go through `called` and `error_of`, unchanged since main: -10000 with the SQLSTATE, and USQ087 for one set of several.
  - Dynamic SQL into a missing table with SQL Server or Db2: yes, main gave the SQLCODE, now USQ113 ends the run. A regression, but narrow: dynamic SQL or ALLOWNULLCHAR, a level-49 group with a backslash or non-ASCII text, and a statement which the server rejects when it is described. Errors of the execution (duplicate key, deadlock) are not touched. A lost connection (08xxx) at the question is. It is a visible refusal on servers which are not checked: acceptable for this batch. Better, for a follow-up: take 08xxx, 42S02 and 42S22 as the error of the statement with every server.
  - Doubt: 42P18 of PostgreSQL ("could not determine data type of parameter", as for `:VX IS NULL`) counts as an error of the statement. With UseServerSidePrepare=0 the execution may succeed where the question fails (from general knowledge, not looked up). Counting 42P18 as not known would be safer.
  - Static text as VARCHAR with every server, and USQ113 at the default, measured and unguaranteed for EXECUTE, OPEN and ALLOWNULLCHAR: right, tested where it happens. en, zh and ja agree; no compile error seen.
- 2026-12-26 12:15 pm: third review: 2 small MUST-FIX; back to the author, with the regression on SQL Server and Db2 (08xxx, 42S02, 42S22) and 42P18 to be fixed here too.
- 2026-12-26 12:18 pm: fixes written; short fourth review started. `shortened` is T0665, decided. A savepoint patch is ready if the EC2 run needs it.
- 2026-12-26 12:18 reviewer, fourth review (by reading, nothing compiled or run). T0616-review4.patch: **PASS**. 80 codes; the test reads row A from a new connection after COMMIT, with 'ABCDEF' as the control; 08xxx, 42S02 and 42S22 for every server asked, 42P18 not known. The docs say that with other servers only these three are errors of the statement and that the rest is USQ113, enough for this batch. en, zh and ja agree; no compile error seen.
- 2026-12-26 12:18 reviewer, T0616-savepoint-if-needed.patch (not applied): right for the default Protocol, **to be changed before use** for the others.
  - In order: SAVEPOINT failing with 25P02 is the answer which the statement would have; ROLLBACK TO and RELEASE run after every error, RELEASE after success; nothing is sent with autocommit or to another server. Without an open transaction the SAVEPOINT makes the driver begin one, as the statement after it would.
  - Wrong with Protocol=7.4-0 (no rollback) and 7.4-1 (whole transaction): INSERT A; INSERT into a missing table with Japanese text; COMMIT. Main loses A, the patch keeps it, and with ASCII text A is still lost. The setting can be in the DSN, so the connection string does not tell it.
  - Way without knowing the setting: after ROLLBACK TO and RELEASE, for an error of class 42 (not 42P18) execute the statement with the text as VARCHAR instead of answering with the error of the question. The execution has the same error, and the driver does what its setting says. Such an error does not depend on the value, so no other bytes are stored. Other classes stay the answer. Test: the row A program with Protocol=7.4-0 and 7.4-1 gives the same for 'ABCDEF' and Japanese text.
  - To see on EC2: that the savepoint is still there after SQLExecDirect. If psqlODBC put its own savepoint around the SAVEPOINT statement and released it, ours would go with it, and ROLLBACK TO would fail unseen, as its error is dropped (`let _ = run(...)`). The row A test shows it.
- 2026-12-26 12:19 pm: fourth review PASS; needs EC2 (batch 281). The author reworks the savepoint patch, which is used only if EC2 shows the need.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:58 pm: committed d8aa00e6c, green on EC2; the PostgreSQL changes made there are reviewed again, the merge goes on in parallel.
- 2026-12-26 15:00 reviewer, d8aa00e6c against review4.tree (by reading; EC2 logs of the author read, nothing run): **PASS**. Level-49 bytes which are not ASCII in a Shift_JIS source: main refused them for every column (`only_ascii` at the value), so nothing that ran stops. Now a binary column gets them (82A0 read back), a column of characters is refused with the same message as on main, before the statement is executed. NULL is seen before the bytes. The other changed expectations (ROWID length, `reached()`) are right, not weaker.
- 2026-12-26 15:01 pm: re-review of d8aa00e6c PASS.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
