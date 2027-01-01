# Statements of Pro*COBOL: cursors, errors, options, dynamic SQL, connections, transactions

The cases are in [cases/procobol-statements.tsv](cases/procobol-statements.tsv). "10.2" and "19" are the editions of the Pro\*COBOL Programmer's Guide.

## 1. Purpose and limits

What a program with embedded SQL does between its statements: which cursor, statement, connection and transaction a statement belongs to, which status it leaves, and where `WHENEVER` and the options hold. For `--sql oracle` at a real database, by `run`, compiled and in Java.

- Host variables, indicators and host tables as such are another area; so are LOBs, the character sets and `VAR`.
- A row whose state is `defect` states what the manual has, not what the program does now.

## 2. Parts

| Part | Where |
| --- | --- |
| Statements, cursors, descriptors, status | `crates/cobaltite-description/src/sql.rs` |
| The database through ODPI-C, SQLSTATE of an error (`state_of_ora`) | `crates/cobaltite-description/src/sql/oracle.rs`, `database.rs` |
| The database through JDBC, a second implementation of the same rules | `crates/cobaltite-java/src/CobolSql.java`, `CobolDatabase.java` |
| The options and configuration files | `crates/cobaltite-rules/src/oracle.rs`, `oracle_config.rs` |
| The programs of the cases | `apps/cobaltite-cli/tests/oracle-statements/<id>.cbl` |
| The table and the programs read by both tests | `apps/cobaltite-cli/tests/statements/mod.rs` |

## 3. Data and states

| What | Scope | Ends |
| --- | --- | --- |
| Cursor and prepared statement | the source file, all programs in it (10.2, 5-10, E-18, E-21) | CLOSE, COMMIT or ROLLBACK by the options, RELEASE of its connection |
| Connection | the run; by the name after `AT`, or the default one (3-3) | RELEASE, the end of the run |
| Transaction, savepoints | one connection (3-10) | COMMIT, ROLLBACK, a data definition statement; rolled back at the end of the run (3-11) |
| SQLCA, SQLSTATE, SQLCODE | the program which declares it; one for all if it is EXTERNAL or a parameter (2-20, 8-5) | set by each executable statement |
| `WHENEVER` | from its place to the end of the source, by condition (8-15) | the next one for the same condition |
| Option | default, system file, CONFIG file, command line, inline, the later one wins; MODE wins over what it sets at a lower level (14-3, 14-4) | |
| ANSI descriptor | LOCAL or GLOBAL (10-10) | DEALLOCATE |

## 4. How the cases are tested

1. `every_row_has_its_program_and_expectation` ties the table and the folder: each row has its program and either `.out` or `.why`, each file its row; the same program expects the same.
2. `programs_which_are_refused` runs those with `.why`: `run`, `compile`, `java` and `check --for` refuse them with that text, before anything runs.
3. `check_flow_and_uses_take_the_programs_which_run` reads the others with `check --for`, `flow` and `uses`.
4. `statements_of_pro_cobol` in `tests/oracle.rs` runs the others at the database in the three ways and compares output, messages and exit status with `.out`; then `<id>-after.cbl`, which shows what stayed in the database.

A row marked `defect` which holds in all ways fails its test, so a correction has to change the row. `.why` of a `defect` has the words expected of the refusal; a correction with other words changes that file too. `COBALTITE_STATEMENTS=PST12` takes only the rows whose id begins so. `<id>.err` is a text of a message: of a warning, which each way has to give but those in `<id>.quiet`, or, with a `no` in the columns run, compiled and java, of the refusal where the statement runs; `.out` then has what was shown before it. For a `defect` with a `no`, `.err` is the present refusal and `.out` the result expected.

## 5. Decisions

- `.args` names a release where the releases differ, as for held cursors (PST-071 to PST-073); the last `--sql` counts. The other rows name none.
- PREPARE has the database parse the text: ODPI-C with `DPI_MODE_EXEC_PARSE_ONLY` (`Database::parse`), Java with DBMS_SQL.PARSE, which gives the same code, offset and message. A text which only part is known of, and the units of PL/SQL which `plsql` gives to the interpreter or the answers, are not parsed (`Executing::parses_at_prepare`).
- PREPARE executes a data definition statement without place-holders through the way of EXECUTE, so that the warning of a unit which does not compile is seen (USQ120) and the transaction ends there. The session marks it (`Session::defined`), and the first EXECUTE of it is 0 and asks nothing: the editions 8.0.3 and older say that PREPARE executes it, the later ones "once the PREPARE is completed". Another EXECUTE, or with MODE=ANSI the first one after the end of a transaction (9-10), is the point USQ122: the program stops, or with `measured` nothing is done, as at the database.
- The mark holds at the connection of the PREPARE (`Session::prepared_at`). At another one, which AT with a host variable names by then, nothing has executed the statement, so EXECUTE and OPEN are refused and never 0.
- Any other statement at another connection than that of its PREPARE is the point USQ126, asked in `Executing::not_parsed` for EXECUTE, DESCRIBE and OPEN. Before it come RELEASE (`logged_off`, `not_freed`), SQL-02122 of an open cursor (`not_closed`), ORA-01003 and, where the program is not connected there, ORA-01012. A host variable of AT with only spaces is the default connection (`Executing::take_at`, E-56).
- What ended a transaction at the connection of a statement after its PREPARE is kept with the statement (`Session::ended`), whatever the MODE, with whether a program of MODE=ANSI did it; a PREPARE removes it. One rule tells what ends a transaction, for USQ127 and USQ122: COMMIT, ROLLBACK, a data definition statement, REQUEST END, ORA-02091, and a block whose text shows it (`block_ends_transaction`), but for its autonomous parts: `autonomous_parts` finds them by BEGIN, IF, CASE, LOOP and END, as their COMMIT ends only their own transaction (PL/SQL Language Reference 19, ch. 6; PST-318). What a stored subprogram does is not seen, and the guide says so. A PREPARE which executes a data definition statement does not count for its own statement.
- ORA-02091 is the end of a transaction by ROLLBACK for cursors, locks and LOBs too, whichever statement ended with it (`ended_by` in `sql.rs`); another error of COMMIT ends nothing (PST-317, `a_commit_which_ends_with_ora_02091_is_a_rollback_3_12_13_3`).
- USQ127 is asked after USQ126, where the program of the statement or the one which ended the transaction has MODE=ANSI, for releases from 8.1 on (`Executing::ended_with_ansi`), and not of a query (C-6; PST-304, PST-319). ANSI14 and ANSI13 are not in the condition of 9-10.
- USQ129 is asked after USQ127, for a statement in `Session::released`, and for that of an open cursor which the end of a transaction may have closed. An EXECUTE with RELEASE_CURSOR=YES puts it there, whether it ended well or not (C-8), or the CLOSE of a cursor whose OPEN had the option (`Open::releases`); a PREPARE removes it. An OPEN which ended with an error puts it there too, as no cursor is open then which holds the statement: its own with the option, and that of the OPEN before it (`Executing::open_failed`). `Executing::releases` asks the option in force at the statement, which `InlineOptions` follows by position, and the version: `OracleOptions::of_version` lets a statement be executed many times up to 8.1.5, whose third number `release` does not have (`release_cursor_by_the_version_9_4_9_6`). HOLD_CURSOR is not asked, as RELEASE_CURSOR=YES overrides it (Table C-1). A data definition statement stays with USQ122 (PST-211, PST-342).
- EXECUTE and EXECUTE IMMEDIATE of a query are the point USQ133 (`Executing::executes_query`), asked after `not_parsed` and so after ORA-01003, ORA-01012, USQ126 and USQ129 (USQ127 is not asked for a query), at the database and with answers. Accepted, the query is opened and closed again under a name of its own and no row is fetched, in Rust and Java alike, as the client of Rust takes no query for an execution. With FOR and host tables no level accepts it. INTO DESCRIPTOR has a refusal of its own (`Executing::returning_into`). OPEN of a query goes its own way (`Executing::executed_by_open`).
- EXECUTE with tables and single items in USING is the point USQ134, decided in the IR (`sql_rows`), so before the run. Accepted, the statement is for one row (`SqlRows::most` is 1), as an OPEN or an INSERT ... VALUES with both, and the run takes the first element of each table; a FOR above 1 is an error there. ARRAYLEN ... EXECUTE is before it.
- PREPARE FROM a name without a colon is a `bareHostParameterSpecification`, as in EXECUTE IMMEDIATE. A statement without quotes is `unquotedText`, whose words the grammar does not parse (in EXECUTE IMMEDIATE those of a block; DELETE, INSERT and UPDATE are parsed), so that `:X` in it is no host variable of the program; the data flow parses it as the text of a literal. The last `;` of a block before END-EXEC ends the statement and is not in the text; it is added again for the database (`bound_text`, and `CobolDatabase` in Java).
- DESCRIBE BIND VARIABLES sets the datatype code and the lengths of the names to 0 from the variables found up to SQLDNUM (`oracle_describe`); DESCRIBE SELECT LIST leaves these elements, as no page has it otherwise.
- A PREPARE with an error marks its name (`Session::unparsed`) until the next PREPARE of it, also where it ends early, without a connection or after RELEASE (`Executing::prepare_failed`); EXECUTE, DESCRIBE and OPEN of it are ORA-01003 before anything goes to the answers or the database.
- OPEN of a cursor of a prepared statement which is no query is the EXECUTE of that statement (`Executing::executed_by_open`), so that host variables, the transaction, SQLERRD(3) and a data definition statement which PREPARE executed are treated in one place. The cursor is then open with no rows (`Open::executed`). It is a query where the first word is SELECT, WITH or a parenthesis. A text which only part is known of may be one, so OPEN is refused with that.
- An open cursor whose statement is prepared again keeps its entry but not its rows (`Open::stale`): FETCH and CURRENT OF are refused, CLOSE is 0, and a good OPEN makes a new entry.
- After an OPEN with an error the cursor has no entry (`Executing::open_failed`), whether it was open before or not: FETCH and CLOSE are the point USQ077, CURRENT OF is SQL-02118 (5-12). SQL-02117 and SQL-02122 are no such errors: the cursor stays open where it was.
- An open cursor knows its prepared statement and its connection (`Open::statement`, `Open::database`), which SQL-02122 needs.
- The errors of descriptors, SQL-02145 to SQL-02148 and SQL-02150, are given before the database is asked (`Executing::no_descriptor`, `ansi_set`, `ansi_describe`); a statement which ends with one changes no descriptor. DESCRIBE INPUT or OUTPUT above WITH MAX is the point USQ161: refused at the DESCRIBE by default, with COUNT = -n, SQLCODE 0 and no items at `unguaranteed`; SQL-02149 is no longer given (`design/procobol-descriptor-points.md`).
- `REF DATA`, `REF INDICATOR` and `REF RETURNED_LENGTH` keep the address which the host variable has at the SET (10-6), whatever a later CALL or SET ADDRESS OF does (PST-380 to PST-389).
  - `Memory::lasting` gives the place; the storage gets a number of its own (`Addresses::hold`), so that no address of a pointer changes, and `Addresses::forget` ends it with its storage.
  - Java keeps the root of the area and the place in it (`Cobol.Area.now`); a parameter with REF is the storage of its argument (`Sharing::addressed`). That of a parameterized section is not, so the translation refuses REF of it (`Translator::sql`, PST-400).
  - Storage which is gone is refused before the statement does anything (`ansi_storage`). No page says what such an address gives ([search](../docs/evidence/sql.md#procobol-ref-data-address)).
- GET DESCRIPTOR with a VALUE above COUNT is "no data found" (10.2, 10-11); above MAX SQL-02147 speaks of it too (Database Error Messages 19, 154-7), so that is the point USQ124.
- The place-holders of a dynamic statement are counted against the host variables of USING before the answers or the database are asked (`not_one_for_one`; 10.2, 9-11, 9-22), so both refuse alike.
- `CURRENT OF` in any program of the source makes a cursor one FOR UPDATE (10.2, 3-16), which `WITH HOLD` must not be (3-11): refused before the run (`foreign_cursors`, crates/cobaltite-ir/src/sql.rs).
- RETURNING of a prepared statement goes the way of a static one (`returned_row`): the text gets `INTO` with a bind variable for each item of the INTO descriptor, whose `REF DATA` gets the value (`ansi_returned`).
- Each appearance of a place-holder in a dynamic block is a bind variable of its own (`bound_dynamic`; 10.2, 9-22). Where USING gives one host variable for several of them (6-14), those which the block only reads give none, as output values go to output host variables (9-22): by the text (`gives`), and for an argument of a call by its parameter, which the database is asked for (`raw_reads`; with host tables `table_reads`, which has the database compile the block with the same bind variables in a branch that is not taken; the interpreter of PL/SQL tells it after the block: [procobol-calls-and-nulls.md](procobol-calls-and-nulls.md#only-read)). USING has no cursor variables (6-27). The block of the question is nested, so it goes without PRAGMA AUTONOMOUS_TRANSACTION, which only a block that is not nested can have (`not_autonomous`; PL/SQL Language Reference 19, "AUTONOMOUS_TRANSACTION Pragma"). Only ORA-06550 tells that the parameter is not IN; another error of the database ends the statement (`compiled_so`). The host variable takes the value of the one which is left, or of all where they have one (`one_value`). Two different ones are the point USQ125: before the block where its text gives both a value (`refuse_two_places`), else after it (`is_taken`), with a message which says that the block was executed.
- INSERT with SET, with several rows in VALUES and with BY NAME or BY POSITION (23ai, chapter 18) goes to the database as it is. The guide's own diagram of INSERT (26, E.30) has none of them, as it has not t_alias; what the SQL Language Reference of the release has counts (PST-390 to PST-395). GRANT is read with all forms of the SQL Language Reference 26 (PST-399).
- A password in a statement is `***` in all that is shown (`cobaltite_core::password`, `Secrets` in `CobolSql.java`): one reading by tokens, which goes on into literals and through the `||` and the functions of a block, so that what is joined after IDENTIFIED BY is hidden (PST-396 to PST-398).
- What has to be declared first in the source is looked at in the whole source, in the order of the text (`declared_before_use`, crates/cobaltite-ir/src/sql.rs), as the scope of the inline options is (`inline_options`).
- Each program makes its own table `CBL_PS<number>`, so that all rows run at the same time.
- The expected result is of the guide. Where two editions disagree the later one counts: ORA-01400 has SQLSTATE 23000 (19, Table 8-4), not 72000 (10.2, 8-26).
- What the precompiler has to refuse (a cursor declared twice, one used before its declaration, `THRU` in `WHENEVER`) is expected before the run, as there would be no program to run.
- FOR and host tables with CURRENT OF are refused when the program is lowered (`sql_rows` in `crates/cobaltite-ir/src/sql.rs`), before any other rule of tables, so that `run`, `compile`, `java` and `check` give the same message (7-5, 7-11, 7-13; PST-321 to PST-324). CURRENT OF is looked up in the tree, not in the text, where a literal may have it (PST-325). FOR before a LOB statement (13-6) is no form of the grammar (PST-326).
- The current row of a cursor, the ROWID which its last FETCH got (`Session::current_rows`), belongs to the runtime context, as the cursor does: `Session::swap_context` changes it with the open cursors and the prepared statements (12-6, 12-7; PST-327 to PST-329).

## 6. Refusals where a statement runs

| What | Row |
| --- | --- |
| `EXECUTE ... USING` with fewer or more host variables than place-holders: an error, but no page says which ([search](../docs/evidence/README.md#procobol-another-number-of-host-variables)) | PST-084, PST-096 |
| `EXECUTE ... USING` with one host variable for a place-holder which occurs twice in a block (point USQ123, as those above) | PST-240 |
| The same with `EXECUTE IMMEDIATE`, which has no USING; no level accepts USQ123 | PST-267, `another_number_of_host_variables_9_11_9_22_usq123`, `place_holders_without_using_usq123` |
| A host variable for several place-holders to which the text of a block gives a value (point USQ125), before the block runs | PST-262, PST-265, PST-275; accepted: PST-266 |
| The same for arguments of a call which come back with different values, after the block, whose uncommitted changes are rolled back as the program ends (3-14) | PST-272, PST-273, PST-277, PST-278; accepted: PST-264 |
| No refusal: one host variable for place-holders of which the block gives a value to one only | PST-239, PST-269, PST-270, PST-271, PST-274, PST-276, PST-279 |
| GET DESCRIPTOR with a VALUE above WITH MAX (point USQ124) | PST-254; accepted: PST-263 |
| RETURNING into a descriptor with another COUNT (point USQ041), without `REF DATA`, or without `INTO DESCRIPTOR`; `INTO DESCRIPTOR` of a statement without RETURNING; more than one row; not yet: `FOR n`, a handle in `REF DATA` | PST-246 to PST-250, `returning_into_descriptor_10_17_10_18`, `ansi_arrays` |
| FETCH, EXECUTE or OPEN with a descriptor whose REF is of storage which is gone ([search](../docs/evidence/sql.md#procobol-ref-data-address)) | PST-386 |
| DESCRIBE INPUT or OUTPUT of more items than WITH MAX (point USQ161), refused at the DESCRIBE; with `unguaranteed` COUNT = -n and no items; a FETCH into a descriptor with COUNT below 0 stores nothing | PST-114, PST-256, PST-257, `errors_of_descriptors_sql_02145_to_02150`, `describe_above_max_usq161_10_22_10_23_154_7`, `describe_above_max_then_statements_usq161`, `describe_above_max_fetch_into_descriptor_usq161` |
| DESCRIBE OUTPUT with TYPE_CODE=ANSI at a database (search in [databases.md](../docs/using/input/databases.md)) | PST-106 |
| A text of a block longer than its CHARF host variable | PST-174 |
| OPEN of a cursor with MODE=ANSI, ANSI14 or ANSI13 which is open at another connection: SQL-02117 and SQL-02122 are both for it (Database Error Messages 19, 154-3; [search](../docs/evidence/README.md#procobol-a-cursor-or-statement-at-another-connection-sql-02117-and-sql-02122)) | PST-192 |
| PREPARE or OPEN at another connection where REQUEST BEGIN or END, or COMMIT with MODE=ANSI14 (USQ080), may have closed the cursor | `a_cursor_open_at_another_connection_sql_02122_154_3` |
| FETCH of a cursor whose OPEN executed a statement which is no query ([search](../docs/evidence/README.md#procobol-open-and-fetch-of-a-cursor-whose-statement-is-no-query)) | PST-197 |
| PREPARE of a unit of PL/SQL which does not compile (point USQ120) | PST-189 |
| A second EXECUTE or OPEN of a data definition statement (point USQ122); with MODE=ANSI the first one after the end of a transaction | PST-201, PST-210, PST-315 |
| EXECUTE, OPEN or DESCRIBE of another statement at another connection than its PREPARE (point USQ126) | PST-280, PST-282, PST-284, PST-286, PST-288, PST-289, PST-294, PST-295 |
| EXECUTE, OPEN or DESCRIBE of a statement which is no query after the end of a transaction, with MODE=ANSI (point USQ127) | PST-296, PST-302, PST-303, PST-305, PST-307, PST-310, PST-311, PST-313, PST-316, PST-320 |
| EXECUTE, OPEN or DESCRIBE of a statement executed with RELEASE_CURSOR=YES, without another PREPARE (point USQ129) | PST-332, PST-335, PST-336, PST-337, PST-339, PST-346, PST-347, PST-360, PST-361 |
| EXECUTE or EXECUTE IMMEDIATE of a query (point USQ133) | PST-348, PST-349, `execute_of_a_query_usq133_9_3_9_6` |
| EXECUTE with tables and single items in USING (point USQ134) | PST-368, `execute_using_tables_and_items_usq134_9_11_e_30` |
| EXECUTE or OPEN of a data definition statement at another connection than its PREPARE ([search](../docs/evidence/README.md#procobol-a-cursor-or-statement-at-another-connection-sql-02117-and-sql-02122)) | PST-202, PST-203 |
| FETCH or CURRENT OF after the statement of the cursor was prepared again, without a good OPEN | PST-205, PST-217, `fetch_after_the_statement_is_prepared_again_c_6` |
| FETCH after an OPEN with an error (point USQ077) | PST-206, PST-207, PST-219 |
| OPEN of a cursor for a text which only part is known of | `open_of_a_text_known_in_part_11_22` |
| PREPARE in Java by a user who cannot call DBMS_SQL | `prepare_in_java_needs_dbms_sql_9_14` |
| FETCH of a cursor WITH HOLD which ROLLBACK closed, from 11.2 on (point USQ077) | PST-072 |

## 7. Known limits

Not settled:

- What SQLCODE an unhandled NO_DATA_FOUND of a block gives (PST-171). The row holds that the three ways do the same.
- The SQLSTATE of SQL-02145 to SQL-02150, which Table 8-4 does not have. The rows show the SQLCODE only.

Not covered by a row of this table:

- Cursor variables; CONTEXT and THREADS.
- CONNECT with ALTER AUTHORIZATION, SYSDBA or SYSOPER; AUTO_CONNECT (3-7, 3-8).
- COMMIT with COMMENT or FORCE.
- ORASTXTF 2 and 3, and the cache counters of the ORACA (8-19, 8-20).
- WHENEVER DO PERFORM with TIMES, UNTIL or VARYING (8-12); ASSUME_SQLCODE (8-28).
- FOR with GET DESCRIPTOR of DATA by value, and another array size than that of ALLOCATE (10-7).
