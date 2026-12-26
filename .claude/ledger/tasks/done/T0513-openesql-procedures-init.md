---
id: T0513
title: "OpenESQL through ODBC: stored procedures (CALL), INIT auto-connect"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 69
progress: 100
state: merged
worktree: ../koopa-rs-t0616-openesql-binary
branch: t0616-openesql-binary
depends: T0512
updated: 2026-12-26 15:23
commits: d8aa00e6c, dce3e6631, 8d444b2e6
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05130
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-26 11:06 → 11:20 procobol-engineer, 14 min
- 2026-12-26 11:33 → 2026-12-26 11:42 procobol-engineer, 9 min (review round, one session for both tasks)
- 2026-12-26 11:51 → 2026-12-26 11:57 procobol-engineer, 6 min (second review round, one session for both tasks)
- 2026-12-26 12:09 → 2026-12-26 12:12 procobol-engineer, 3 min (third review round, one session for both tasks; the split is an estimate)
- 2026-12-26 14:33 → 2026-12-26 14:58 procobol-engineer, 17 of 25 min (EC2, one session for both tasks; the split is an estimate)
- 2026-12-26 15:01 → 2026-12-26 15:14 procobol-engineer, 13 min (fix after the re-review)
- 2026-12-26 15:16 → 2026-12-26 15:23 procobol-engineer, 7 min (second fix)

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-26 11:20 procobol-engineer: pages found first: CALL iaq1742951816041, EXECSP gmc1742952483983, result sets yiw1742952217328 and qez1742952484255, INIT ibk1742952485065, DB njx1742952484881, PASS kwt1742952485167, -1 hqm1742952528237, OPEN HRDBRHESQL0L.
- 2026-12-26 11:20 procobol-engineer: code, tests and docs written, nothing compiled or run (box stopped). progress 75: how psqlODBC takes {call} and output parameters is open until EC2.
- 2026-12-26 11:20 procobol-engineer: the web search found the pages which say that CLOSE updates the output host variables, so the planned USQ113 is executed instead.
- 2026-12-26 11:42 procobol-engineer: review points 1 to 4, the masking of passwords and the two doubts done in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review.patch`. Nothing compiled or run.
- 2026-12-26 11:42 procobol-engineer: two of my new tests used INIT where Java refuses it; split into `password_of_init_is_not_shown_kwt1742952485167` (NOT_YET) before the patch was made.
- 2026-12-26 11:57 procobol-engineer: passwords by the grammar's rules, in the graph too; type of what comes back asked for; in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review2.patch`. Nothing compiled or run.
- 2026-12-26 12:12 procobol-engineer: nested CONNECTs masked in the graph; in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review3.patch`. Nothing compiled or run.
- 2026-12-26 14:37 procobol-engineer: first ODBC run: 5 tests of calls fail. psqlODBC makes a function call of the escape sequence, so a procedure fails with 42809, and a function which gives a set of rows for `:N = CALL` was not seen as one.
- 2026-12-26 14:58 procobol-engineer: calls to PostgreSQL go as SQL (Result); 58/58; committed d8aa00e6c.
- 2026-12-26 15:04 procobol-engineer: MUST-FIX confirmed with PostgreSQL 16.16: -10000 for each call of a routine with INTEGER, SMALLINT and BIGINT, by a procedure, a function and a cursor.
- 2026-12-26 15:14 procobol-engineer: fixed, committed dce3e6631.
- 2026-12-26 15:23 procobol-engineer: directions fixed, committed 8d444b2e6. ODBC 28/28 and 60/60; with description, rules, interp sql and java sql 988 passed, 0 failed; no warnings.

## Result

Second fix, commit 8d444b2e6 (sql/odbc.rs: given, columns_of, agrees; sql/odbc/driver.rs: Sent, text_of_call):
- Compared is only whether a parameter comes back. OUT for INOUT sends NULL; a function has a place for an INOUT parameter and none for an OUT one, whatever the call says.
- A cursor may send an INOUT parameter only (default, IN or a literal); a literal for an OUT parameter stays refused. The columns of the row are found by the declaration, so CLOSE gives the other parameters too.
- EXECSP with OUT or INOUT for an INOUT parameter is refused, before the call.
- Test directions_of_parameters_of_postgresql_through_odbc_iaq1742951816041_gmc1742952483983; rounding in numbers_for_routines_....

Fix after the re-review, commit dce3e6631:
- Numbers (point 1): cast to the type of the parameter from pg_proc, CAST(CAST(? AS numeric) AS integer); real and double precision for COMP-1 and COMP-2. Not as SQL_VARCHAR: the digits of a PIC S9(3)V9, such as 2.0, are no text of an integer. sql/odbc/driver.rs:830 (text_of_call), 857 (routines), sql/odbc.rs:277. Test numbers_for_routines_of_postgresql_through_odbc_iaq1742951816041.
- Directions (point 2): where one routine fits by the number and names of the parameters, IN, INOUT and OUT are compared before the call (sql/odbc.rs:318, 339). This also refuses a cursor which gives an INOUT parameter of a procedure as IN; before, FETCH could read its row. With host tables it is refused before the first set, not as USQ087 (sql/to_odbc.rs:2325). The refusal of the columns after the call stays for a function which gives a composite type and for several routines which fit.
- Point 3: `? = CALL f(:A, :B OUT)` is refused from the text (sql/odbc.rs:468), and the result of a function with several values before the call. USQ112 is not used at CLOSE: its text is about a CALL without a cursor. No row or several rows at CLOSE stay plain refusals after the call; a point of their own needs the search of evidence.md first.
- Left as visible errors: a procedure and a function of one name which both fit (CALL is sent); pg_temp.p (taken for a function, 42809); a function which returns void (USQ112); several routines of one name with as many parameters (no cast, so 42883 for integers); VARIADIC and pseudo-types (no cast); a number inside an expression, F(:H).
- Tests on EC2: ODBC 28/28 and 59/59; with description, rules, interp sql and java sql 985 passed, 0 failed; both checks without warnings. Not run: golden, NIST, Oracle, the rest.

First commit:
State: review. Commit d8aa00e6c (with T0616) in t0616-openesql-binary.
- Behaviour changed since the third review, with kind = "postgresql" only; needs a review:
  - A procedure is called with `CALL name(...)`, NULL for OUT, and a function with `SELECT * FROM name(...)` (sql/odbc.rs:256). Which it is is asked in pg_proc before each call (sql/odbc/driver.rs:838, one more query).
  - What comes back is read from the row, by the declared order or by the parameter names (sql/odbc.rs:272, driver.rs:854). FETCH of the cursor of a call can read that row too, and CLOSE gives its values (driver.rs:1020, 1034).
  - New refusals after the call: the columns are not those of the host variables (sql/odbc.rs:272); at CLOSE a function which gives no row or more than one (driver.rs:158). Tests calls_of_postgresql_through_odbc_iaq1742951816041, calls_for_postgresql_iaq1742951816041.
- Expectations of tests corrected:
  - CLOSE of the cursor of a call with AUTOCOMMIT is refused, as that of every cursor on main (the commit after OPEN may have closed it).
  - With kind = "db2" against psqlODBC only a function can be called; the test of the binary type uses one.
- Not checked: the escape sequence with a procedure, as no driver of SQL Server, MySQL or Db2 is here.
- An IN host variable for an INOUT parameter, with an OUT one for an IN parameter, gives the value to the wrong host variable: the declaration is not compared.
- Tests on EC2: `cargo check --locked --workspace --tests` and with the features `odbc`: no warnings. tools/odbc-test.sh (PostgreSQL, psqlODBC): description 27/27, interp sql 58/58. Without a database: core lib, semantics model, description, graph, rules, ir, interp sql and micro_focus_defaults, cli json, input and graph, java sql and unspecified, all passed (1267 with the ODBC runs, 0 failed). Not run: golden, NIST, the rest of the workspace, Oracle.

Earlier states of this section, before EC2:

State: blocked, needs EC2. Nothing is compiled or tested yet.
- Patch: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0513.patch` (31 files), after T0616.patch. The two apply in order (checked with `git apply --cached`).
- Done, through ODBC:
  - CALL and EXECSP with IN, OUT and INOUT, literals, names (PostgreSQL), the result, and host tables with FOR.
  - Result sets by a cursor, GET NEXT RESULT SET (also of a cursor of several queries), and CLOSE, which gives the result and the output parameters.
  - INIT connects at the start with DB and PASS, with a database or with answers; a failure is -1, "Autoconnect failure". INIT=PROT and INIT=P make no connection and are no longer refused.
- Review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review.patch`, after T0513.patch:
  - `:N = CALL` of anything but exactly one row is USQ112 (default and unguaranteed): `result_sets_through_odbc_...`.
  - AUTOCOMMIT is left as it is. Every refusal after the procedure ran ends with what becomes of its changes (`Executing::after_procedure`, sql/to_odbc.rs). Test with AUTOCOMMIT on and off, for CALL and CLOSE, and for a procedure with its own COMMIT: `changes_of_procedures_through_odbc_hrdbrhsqlo06`.
  - Results without columns are passed over at OPEN of a call and at GET NEXT RESULT SET. The test does it with a batch in a prepared cursor; that at OPEN of a call has no test, as PostgreSQL gives no such result.
  - Passwords are `***` (cobaltite-rules/src/password.rs; `withoutPassword` in CobolSql.java) in messages, the record of the statements with the values of host variables, `cobaltite ir`, comments of the translation, messages of the driver about CONNECT, and PASS in messages about the directive. The translated program still holds the password, as it connects with it. Tests: password.rs, `passwords_of_connect_are_not_shown_bcj1764777205979`, `password_of_init_is_not_shown_kwt1742952485167`, `init_through_odbc_hqm1742952528237`, `run_shows_no_password_of_connect_bcj1764777205979`, `comments_have_no_password_bcj1764777205979`.
  - A BYTEA which comes back is taken as a binary column, by the kinds of the row which PostgreSQL gives (`as_columns`, driver.rs): bytes into a level-49 group, USQ033 for PIC X without PICXBINARY. Test `binary_parameters_through_odbc_tvg1742952540748_guid_4c913416`. Other servers: not told, not checked.
- If psqlODBC does not take {call} as needed, the alternative for PostgreSQL:
  - Text, in `call_of` (sql/odbc.rs, which has the server): a call with a result is `SELECT * FROM f(?, ...)`; one without is `CALL p(?, NULL, ...)`, NULL for each OUT; a name is `name := ?` in place of `name => ?`.
  - Values, in `call` and `rest_of_call` (sql/odbc/driver.rs): no parameter is bound for output; the first row is read as `fetched` does, and its columns are the values of the INOUT and OUT parameters in their order, or the result. A second row stays USQ112.
  - For a cursor, `opened` keeps the text; CLOSE takes the values from the first row, so `open_call` has to read it ahead for a procedure with OUT.
  - A CALL without a result which names a function fails then (PostgreSQL has CALL for procedures only); the expected values of the other tests stay.
- Points: USQ111 and USQ112 new, UDI012 retired (hqm1742952528237 settles it). 385 points, 639 inventory rows. USQ113 to USQ115 are not used.
- Refusals and their tests (cases.rs unless said):
  - USQ111, a later start and ENTRY: `init_in_a_later_program_usq111_ibk1742952485065` (default and unguaranteed).
  - USQ112, a result set without a cursor; a cursor of a call with a scroll option, a concurrency or a sensitivity; GET NEXT RESULT SET of a cursor which is not open: `result_sets_through_odbc_yiw1742952217328_qez1742952484255_hrdbrhesql0l` (USQ112 at default and unguaranteed).
  - INIT without DB, and PASS=MFV_...: `init_with_answers_ibk1742952485065`. A program which reads SQLSTATE after -1: `init_through_odbc_hqm1742952528237`. INIT=other: `init_db_and_pass_of_open_esql_...` (options.rs).
  - NULL without an indicator: `calls_through_odbc_iaq1742951816041`. An error in one of several calls, USQ087: `calls_with_host_tables_through_odbc_yiw1742952217328`.
  - A left-out parameter, a literal with a direction, DECLARE CURSOR as a parameter, a name in a host variable, text after the parameters, names with other servers: `calls_through_odbc_iaq1742951816041` (from a program), `calls_of_stored_procedures_iaq1742951816041_gmc1742952483983` (odbc.rs).
  - A length from the driver which is not in the buffer: `parameters_which_come_back_through_odbc_iaq1742951816041` (driver.rs; psqlODBC gives none).
  - `sets` in the answer of CLOSE of another cursor: `close_of_a_procedure_gives_what_comes_back_hrdbrhesql0l`.
- Java: CLOSE with `sets` is ported. INIT is refused before running (`init_of_open_esql_is_refused_in_java_ibk1742952485065`). The four ODBC tests and the two INIT tests are in NOT_YET (T0514).
- Open, to see on EC2:
  - Whether psqlODBC calls procedures as well as functions with {call}, takes `=>` in it, and fills bound output parameters. If not, the text for PostgreSQL has to be made here; the expected values of the tests stay.
  - A USQ112 refusal comes after the procedure ran, as it cannot be known before; the run then rolls back. A function of PostgreSQL called without a host variable for its result is refused so too.
- Files outside the claims: cobaltite-rules (options.rs, registry), cobaltite-ir (sql.rs, statements.rs), cobaltite-runtime/src/sql.rs, cobaltite-java (lib.rs, CobolSql.java, Unspecified.java), tools/odbc-test.sh, docs.
- Second review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review2.patch`, after T0616-T0513-review.patch:
  - The masking is now cobaltite-core/src/password.rs (cobaltite-rules passes it on; no new dependency, Cargo.lock unchanged). It goes through the alternatives of `connectStatement` of SQL.kg: password after IDENTIFIED BY, `.`, `/`, USING where TO names the server, ALTER AUTHORIZATION; what no rule takes is hidden. USING after a user which comes first stays the data source (open_esql.rs says so of format 2). Java: `connectParts` of CobolSql.java.
  - One table of forms, cobaltite-core/tests/data/connect-passwords.txt, for: the function itself, message, record and `cobaltite ir` (Rust and Java, `passwords_of_connect_are_not_shown_bcj1764777205979`), comments of the translation, graph. `each_form_of_the_grammar_hides_its_password_bcj1764777205979` fixes the words of the grammar rule, so that a new form fails it.
  - `cobaltite analyze`: `text` masked, no `bytes`; FORMAT 17, so a base layer of 16 is refused and a new one is needed; docs/ai/graph-export/README.md, Passwords. Test `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`, also for `unknown` and `check`, whose text of what is not understood showed it.
  - What comes back from servers other than PostgreSQL: SQLDescribeParam tells a binary parameter; not known (kind = "mysql", an error) refuses a PIC X or level-49 OUT before the procedure runs. Test `binary_parameters_through_odbc_tvg1742952540748_guid_4c913416` (kind = "db2" by a cursor, "mysql").
  - Open: other statements with a password (CREATE USER ... IDENTIFIED BY as text of dynamic SQL or a definition) are not masked. On EC2: whether psqlODBC describes the parameters of {call}.
- Third review round, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review3.patch`, after T0616-T0513-review2.patch:
  - `text` of a statement has `***` for each CONNECT in it, before the cut at 200 characters, and no `bytes` then (`without_passwords`, cobaltite-graph/src/lib.rs). Test `passwords_of_nested_connects_are_not_in_the_graph_bcj1764777205979`: IF, EVALUATE with an IF in it, inline PERFORM, the cut within the password, `bytes` kept without a password.
  - The other fields of the graph have names, numbers and fixed words, not the text of a statement (read through; the test looks at the whole graph and the manifest).
  - Found on the way: `EXECUTE SQL CONNECT` was not masked, as only EXEC was known. Fixed in Rust and Java; tested in Rust.
  - Counts now 386 points, 640 rows (USQ113, T0616).
  - Open, not changed and not proven by a program: `shortened` of cobaltite-ir/src/syntax.rs quotes the first 60 characters of a statement which is not supported; one with a branch in which a CONNECT is could show its password there.
- EC2 commands, in order (all five patches are in the worktree, uncommitted; commit one after the other from the tree ids in C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/t0616.tree, t0513.tree, review.tree, review2.tree and review3.tree, or from the patches):
  1. `ec2.sh t0616-openesql-binary 'cargo check --locked --workspace --tests'`
  2. `ec2.sh t0616-openesql-binary 'cargo check --locked --tests -p cobaltite-description -p cobaltite-interp --features cobaltite-description/odbc,cobaltite-interp/odbc'`
  3. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-semantics --test model; cargo test --locked --no-fail-fast -p cobaltite-description --lib; cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test micro_focus_defaults'`
  4. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
  5. `ec2.sh t0616-openesql-binary 'cargo test --locked --no-fail-fast -p cobaltite-core --lib; cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-ir; cargo test --locked --no-fail-fast -p cobaltite-cli --test json --test input --test graph'`
  6. `ec2.sh t0616-openesql-binary 'bash tools/odbc-test.sh --no-fail-fast'` (PostgreSQL and psqlODBC)
  Filter with `test result|FAILED|panicked|error:|overflow|signal`.

## Notes for others
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0616-openesql-binary, code first without the box (batch 281).
- 2026-12-26 11:20 procobol-engineer: T0514 ports CALL, EXECSP, result sets and INIT to JDBC; its list is in NOT_YET of cobaltite-java/tests/sql.rs.
- 2026-12-26 11:22 pm: written; sent to the OpenESQL reviewer.

## Review

- 2026-12-26 11:27 reviewer (read only, nothing compiled): **MUST-FIX**.
  1. Rows lost silently (to_odbc.rs `called_procedure`, `own_row`): with PostgreSQL and any parameter or result which comes back, every result set is taken for the row of the output values. `:N = CALL CBL_ODBC_S(:I)`, the SETOF function of the test, gives two rows: N gets the first, the second is dropped, SQLCODE 0. Only one row may be the own row: `rest_of_call` has to tell whether there was more than one, and that is USQ112. Test at default and unguaranteed.
  2. USQ112 with autocommit: docs/unspecified-behaviour.md (en/zh/ja) says "what the procedure changed is rolled back". With AUTOCOMMIT, TRANSACTION=AUTO or ESQLVERSION=2.0 the driver has committed it, and the run says nothing. The same holds for the other refusals after the call (NULL without an indicator, a length which is not in the buffer). It cannot be told before the call in general. Either run the call with autocommit off and commit when nothing is refused, or say in message and docs that the changes stay; test with AUTOCOMMIT.
  3. Results which are row counts (driver.rs `next_results`, `opened`): SQLMoreResults also stops at the count of an INSERT or UPDATE of the procedure (SQL Server without NOCOUNT). GET NEXT RESULT SET then gives 0 although qez1742952484255 promises a result set, and OPEN stands on a result without columns, so FETCH is an error. Skip results with no columns, at OPEN and at GET NEXT RESULT SET, until one has columns or there is no more. By reading; psqlODBC may not show it.
  4. docs/using/input/openesql.md:168: two list items are on one line ("see `INIT` below;- `JNDI` ..."). zh and ja are right.
  - Doubts:
    - {call}, `=>`, output parameters: one session of tools/odbc-test.sh settles them (`calls_through_odbc_...`, `result_sets_...`), but the alternative in Result is only "the text has to be made here". Write down which: SELECT * FROM f(...) for functions, CALL p(..., NULL) for procedures, output values read from the row.
    - An OUT parameter of type bytea into a PIC X or level-49 group is bound as SQL_C_CHAR (`receiving_of`), so the driver may give its hexadecimal text, where a column gives the bytes (T0616). No test; check in the same session, else refuse.
    - The text of the CONNECT of INIT has PWD=..., which refusals and "no answer" messages print. Mask it.
  - Checked, no finding: UDI012 is rightly retired (hqm1742952528237: -1 "Autoconnect failure", "SQL(INIT) was used, and automatic CONNECT failed"); USQ111 is refused before a statement of the program runs; a second result set of a CALL reaches USQ112 for other servers; error for one of several sets is USQ087, a cut value goes through `with_cut`; output values at CLOSE; Pro*COBOL is not touched (`oracle.is_some()` returns first); Java refuses INIT in the translation and ODBC kinds when it reads the description; tests at the places at default and unguaranteed for USQ111 and USQ112; 385 points, 639 rows, 3 Java rows each; three languages. No compile error seen.
- 2026-12-26 11:27 pm: MUST-FIX sent back; AUTOCOMMIT stays as set, refusals after a call say what stays; passwords masked everywhere.
- 2026-12-26 11:42 pm: fixes written; sent to re-review.
- 2026-12-26 11:44 reviewer, re-review of T0616-T0513-review.patch (by reading): points 1 to 4 are done: other than one row is USQ112 for `:N = CALL` too; AUTOCOMMIT stays as set and each refusal after the call says what becomes of the changes, tested with it on and off, for CALL and CLOSE; results without columns are passed over at OPEN and GET NEXT RESULT SET; the list is right. **MUST-FIX** for the passwords, which are still shown in:
  1. `cobaltite graph`: `text` (and `bytes`) of a statement in crates/cobaltite-graph/src/lib.rs (`text`, `text_bytes`) are the source text of the CONNECT. The indexer stores that JSON. Mask `text`, leave out `bytes` where something was masked; test.
  2. `CONNECT TO D USER U USING P`: SQL.kg:1206 (`password = ( IDENTIFIED BY | USING | '.' | '/' ) connectionValue`) has USING before the password after USER; password.rs and CobolSql.java know USING only as the data source, so literal and host variable value are shown.
  3. A `.` which stands between two parts, of the same rule: `USER 'A'.'B'`, `USER :U.:P`. The first gives the words 'A', `.`, 'B' and only `/` is known as separator; the second is one word, whose name `U.:P` matches no host variable, so the value of :P is in the record. Handle `.` as `/`; tests for 2 and 3 in Rust and Java.
  - The values: masking in the JSON is right, and hits only host variables written in the CONNECT itself (the password; the part after `.` or `/` of the user; PWD in a connection string). Unrelated items are not touched.
  - No leak found in: messages of the driver, INIT, directives, `cobaltite ir`, run --json, cobaltite sql, comments and exceptions of the generated Java. The text of the statement inside the Java class has it, as the docs say.
  - Binary OUT values from servers other than PostgreSQL: silent. `as_columns` does nothing without a row, so a PIC X or level-49 group gets hexadecimal digits with SQLCODE 0. The docs say only "the other servers are not checked": say what can come (en/zh/ja), or ask SQLDescribeParam.
  - Minor: docs/using/json.md says of `statement` "its text, as it is in the program", two lines below the new sentence on `***`.
  - Counts 385 / 639; en, zh and ja agree; no compile error seen.
  - For point 1: the text there begins with EXEC SQL, which `in_statement` does not take for a CONNECT; and cobaltite-graph has no dependency on cobaltite-rules yet, so Cargo.lock changes with its Cargo.toml.
- 2026-12-26 11:45 pm: 1 MUST-FIX each sent back (bytes as text in dynamic SQL; password forms and graph).
- 2026-12-26 11:58 pm: fixes written; re-review.
- 2026-12-26 12:00 reviewer, re-review of T0616-T0513-review2.patch (by reading, nothing compiled or run): the forms of 11:44 (USING after USER, `.` and `/` between two parts) are done in Rust and Java, over one table of 29 forms. **MUST-FIX**, one leak left in the graph (crates/cobaltite-graph/src/lib.rs:423-428):
  1. Only a statement whose verb is EXEC SQL is masked, but the `text` of a statement holds the statements in it: tests/graph/control/expected.jsonl has "IF N = 1 EXIT PROGRAM END-IF". So `IF A = 1 EXEC SQL CONNECT 'U' IDENTIFIED BY 'P' END-EXEC END-IF` shows P in the `text` of the IF, and in its `bytes` if it has them. The same for EVALUATE, inline PERFORM, READ AT END and the like. Mask each CONNECT inside the statement (its connectStatement nodes), before the cut to 200 characters, and leave out `bytes` then. Test: a CONNECT in an IF and in an EVALUATE. The new test has only statements at the top level.
  - Format 17 is right: FORMAT is part of the key of a unit, and a base of format 16 is refused with "write a new base layer with analyze -o" (analyze.rs:1608), tested. Nothing else in the graph points at `bytes`.
  - The real password still reaches the connection: only what is shown is masked, not s.text. CONNECT of Pro*COBOL is masked by the same rules, and USING after IDENTIFIED BY stays the server. CONNECT CURRENT ... TO (CODASYL) is left alone.
  - The move to cobaltite-core needs no change of Cargo.toml or Cargo.lock. en, zh and ja agree; no compile error seen.
- 2026-12-26 12:00 pm: re-review 2: MUST-FIX (see Review); back to the author.
- 2026-12-26 12:13 pm: fixes written; third review started.
- 2026-12-26 12:15 reviewer, re-review of T0616-T0513-review3.patch (by reading, nothing compiled or run): **PASS**. Each EXEC SQL inside a statement is masked before the cut, `bytes` is left out then and kept without a password; tested for IF, EVALUATE, inline PERFORM, a cut within the CONNECT, and EXECUTE SQL. EXECUTE is the same change in Java; no Java test (T0665).
  - `shortened` (T0665) does leak. Dialect MF, F an indexed file: `READ F PREVIOUS AT END EXEC SQL CONNECT 'U/PW1' END-EXEC END-READ`. The grammar takes PREVIOUS (Cobol.kg:7012), crates/cobaltite-ir/src/files.rs:939-951 has it only for GnuCOBOL and refuses the statement with its first 60 characters, which have PW1 (by reading: the text begins with READ, so `in_statement` finds no CONNECT). Main shows it too, so it is not of this batch.
- 2026-12-26 12:15 pm: third review PASS; needs EC2 (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:58 pm: committed d8aa00e6c, green on EC2; the PostgreSQL changes made there are reviewed again, the merge goes on in parallel.
- 2026-12-26 15:00 reviewer, d8aa00e6c against review4.tree (by reading; EC2 logs of the author read, nothing run): **MUST-FIX**, one point:
  1. A call with an INTEGER or SMALLINT parameter fails at PostgreSQL (driver.rs:448, number parameters go as SQL_DECIMAL). `CREATE PROCEDURE P(IN A INTEGER, OUT B INTEGER)`, `CALL P(:I, :N OUT)` with I PIC S9(4) COMP: expected SQLCODE -10000, 42883, "procedure p(numeric, unknown) does not exist". The type reaches the server: odbc1.log:154 has "cbl_odbc_p4(numeric) is a procedure" for a PIC S9(4) COMP. PostgreSQL casts numeric to integer only in assignments, not to find a routine. The same for functions, and for COMP-1 into NUMERIC. No test shows it: every numeric parameter of every routine in cases.rs is NUMERIC. Way: in a call at PostgreSQL send numbers as SQL_VARCHAR of their digits, which the driver leaves without a type (as the level-49 test shows for BYTEA), so that the server takes that of the parameter. Test with INTEGER, SMALLINT, BIGINT and NUMERIC, for a procedure, a function and a cursor. Not seen running: confirm with that test first.
  - Follow-up, high: value in the wrong host variable, SQLCODE 0. `CREATE PROCEDURE P(INOUT A NUMERIC, IN B NUMERIC)`, `CALL P(:X, :Y OUT)`: B gets NULL, and the new A goes to Y. The program contradicts the declaration, so it is no wrong result of a right program, but it should be an error. Small: `is_procedure` already reads pg_proc; let it give proargmodes too, and where exactly one visible routine has the name, compare the positions of the parameters which come back with the modes o, b and t, before the call (names by proargnames; with overloads or left-out defaults stay with the check of the row). That also moves most of the refusal "the columns are not those of the host variables" (odbc.rs:272) before the call.
  - Refusals after the call: `? = CALL f(:A, :B OUT)` can be refused from the text alone (has_result with another value which comes back), so do that before. No row or more than one at CLOSE cannot be known before. Neither is a registered point: more than one row at CLOSE is the question of USQ112 and should use it; no row needs a point or a page. The messages say what becomes of the changes, which is right.
  - The lookup: schema, search_path (pg_function_is_visible), quoted and mixed-case names (parse_ident) are right; the name is a bound parameter there, and in the call it is the source text as in every static statement, so no injection. A name which is neither gives 42883 through SELECT. In a failed transaction the query itself gives 25P02, which is the SQLCODE. Visible errors only, for a follow-up: a procedure and a function of one name in the search path (always CALL), `pg_temp.p` (nspname is pg_temp_n, so taken for a function), a function which returns void (its row is USQ112).
  - Expectations: CLOSE with AUTOCOMMIT is refused as on main for every cursor, and the rows stay counted: right. The db2 test with a function still tests SQLDescribeParam for a binary value which comes back: right.
- 2026-12-26 15:01 pm: re-review: 1 MUST-FIX (numeric parameters of PostgreSQL calls); fix commit on top, with the check of IN and OUT before the call.
- 2026-12-26 15:13 pm: fix dce3e6631 committed, green; re-review and merge in parallel. The row count at CLOSE of a function's cursor stays a plain refusal in this batch (T0685).
- 2026-12-26 15:16 reviewer, dce3e6631 only (by reading, nothing run): **MUST-FIX**, one point; the casts and point 3 are in order.
  1. Valid usual code refused: sql/odbc.rs, `agrees`, `if a.way != declared`. OUT for a parameter which PostgreSQL declares INOUT is refused. `CREATE PROCEDURE GETDEPT(IN E TEXT, INOUT D TEXT)`, `CALL GETDEPT(:EMP IN, :DEPT OUT)`, the example of iaq1742951816041. Procedures of PostgreSQL 11 to 13 have no OUT, only INOUT (from general knowledge, not looked up here), so there every such CALL is refused. d8aa00e6c ran it rightly: NULL is sent, and the value comes back to DEPT. INOUT for a declared OUT is as harmless: PostgreSQL does not look at the value. No value can go to another host variable in either case. Way: compare only whether the parameter comes back (IN against the other two). Tests: both, by CALL.
     - EXECSP: its page has only OUT and OUTPUT (gmc1742952483983), so an INOUT procedure cannot be called otherwise. OUT sends NULL then, as "an output parameter" says; whether the value should be sent, as OUTPUT of Transact-SQL does, is open: keep EXECSP refused for INOUT until it is settled, or make it a point.
  - Same place, worth doing with it: a cursor of a procedure where nothing comes back to a host variable, `DECLARE C CURSOR FOR CALL P(:X)` or `CALL P(4)` with P(INOUT A). A literal cannot have a direction, and INPUT is the default of the page, whose own cursor example has none. No value can go wrong, and FETCH read the row with d8aa00e6c. Let it through when the call has no parameter which comes back and is opened by a cursor; a plain CALL stays refused before it runs. No regression against main, which has no CALL.
  - Casts, no wrong result found: format_type gives the schema for a type outside the search path and quotes, so the text is safe, and with -1 it gives bpchar, not character(1) (from general knowledge). Out of range is 22003, a domain is checked, an array or a date has no cast (42846), NULL stays NULL. Several routines which fit: no cast, so P(INTEGER) beside P(TEXT) is still 42883 for a number; visible, follow-up.
  - A value with decimals into INTEGER is rounded (2.5 gives 3) without a word, as PostgreSQL does when the same host variable is inserted into an INTEGER column, so the two agree. COMP-1 into NUMERIC keeps six digits, also as for INSERT. Follow-up: one sentence in openesql.md and a test for each.
  - Defaults, VARIADIC, TABLE columns and names: no false refusal found; where they are not understood `aligned` gives None and PostgreSQL decides.
  - `? = CALL f(:A, :B OUT)` and a result of several values: right to refuse before the call with PostgreSQL; the other servers are not touched.
- 2026-12-26 15:16 pm: re-review of dce3e6631: the direction check refuses the page's own example; fix commit follows.
- 2026-12-26 15:22 pm: 8d444b2e6 committed, green; last re-review and merge in parallel.
- 2026-12-26 15:23 reviewer, 8d444b2e6 only (by reading, nothing run): **PASS**. The mapping of `columns_of` (odbc.rs:330) is right for several INOUT and OUT, named arguments in another order, an INOUT with a default left out (its column is counted), and a function with OUT parameters. No routine or several which fit: `columns` by order or name; another number of columns is refused after the call.
  - Follow-up, not blocking: when several routines fit, `agrees` is not asked. `CALL P(:X, :Y OUT)` with P(INOUT A NUMERIC, IN B NUMERIC) and an overload of two parameters, where PostgreSQL chooses the first, puts A into Y silently. The program contradicts the declaration.
  - Follow-up: INOUT for a declared OUT sends the value; one which does not fit the type (spaces for NUMERIC) should be a visible error of PostgreSQL.
  - Style: import order `Described, Given, Diagnostic` and one very long doc line, driver.rs:13 and above :841.
- 2026-12-26 15:24 pm: re-review of 8d444b2e6 PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
