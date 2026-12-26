---
id: T0513
title: "OpenESQL through ODBC: stored procedures (CALL), INIT auto-connect"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.5
actual_min: 32
progress: 75
state: blocked
worktree: ../koopa-rs-t0616-openesql-binary
branch: t0616-openesql-binary
depends: T0512
updated: 2026-12-26 12:12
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

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-26 11:20 procobol-engineer: pages found first: CALL iaq1742951816041, EXECSP gmc1742952483983, result sets yiw1742952217328 and qez1742952484255, INIT ibk1742952485065, DB njx1742952484881, PASS kwt1742952485167, -1 hqm1742952528237, OPEN HRDBRHESQL0L.
- 2026-12-26 11:20 procobol-engineer: code, tests and docs written, nothing compiled or run (box stopped). progress 75: how psqlODBC takes {call} and output parameters is open until EC2.
- 2026-12-26 11:20 procobol-engineer: the web search found the pages which say that CLOSE updates the output host variables, so the planned USQ113 is executed instead.
- 2026-12-26 11:42 procobol-engineer: review points 1 to 4, the masking of passwords and the two doubts done in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review.patch`. Nothing compiled or run.
- 2026-12-26 11:42 procobol-engineer: two of my new tests used INIT where Java refuses it; split into `password_of_init_is_not_shown_kwt1742952485167` (NOT_YET) before the patch was made.
- 2026-12-26 11:57 procobol-engineer: passwords by the grammar's rules, in the graph too; type of what comes back asked for; in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review2.patch`. Nothing compiled or run.
- 2026-12-26 12:12 procobol-engineer: nested CONNECTs masked in the graph; in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/openesql-281/T0616-T0513-review3.patch`. Nothing compiled or run.

## Result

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
