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
- PREPARE executes a data definition statement without place-holders through the way of EXECUTE, so that the warning of a unit which does not compile is seen (USQ120) and the transaction ends there. The session marks it (`Session::defined`), and the first EXECUTE of it is 0 and asks nothing: the editions 8.0.3 and older say that PREPARE executes it, the later ones "once the PREPARE is completed". Another EXECUTE, or with MODE=ANSI the first one after COMMIT or ROLLBACK (9-10), is the point USQ122: the program stops, or with `measured` nothing is done, as at the database.
- The mark holds at the connection of the PREPARE (`Session::prepared_at`). At another one, which AT with a host variable names by then, nothing has executed the statement, so EXECUTE and OPEN are refused and never 0.
- A PREPARE with an error marks its name (`Session::unparsed`) until the next PREPARE of it, also where it ends early, without a connection or after RELEASE (`Executing::prepare_failed`); EXECUTE, DESCRIBE and OPEN of it are ORA-01003 before anything goes to the answers or the database.
- OPEN of a cursor of a prepared statement which is no query is the EXECUTE of that statement (`Executing::executed_by_open`), so that host variables, the transaction, SQLERRD(3) and a data definition statement which PREPARE executed are treated in one place. The cursor is then open with no rows (`Open::executed`). It is a query where the first word is SELECT, WITH or a parenthesis. A text which only part is known of may be one, so OPEN is refused with that.
- An open cursor whose statement is prepared again keeps its entry but not its rows (`Open::stale`): FETCH and CURRENT OF are refused, CLOSE is 0, and a good OPEN makes a new entry.
- After an OPEN with an error the cursor has no entry (`Executing::open_failed`), whether it was open before or not: FETCH and CLOSE are the point USQ077, CURRENT OF is SQL-02118 (5-12). SQL-02117 and SQL-02122 are no such errors: the cursor stays open where it was.
- An open cursor knows its prepared statement and its connection (`Open::statement`, `Open::database`), which SQL-02122 needs.
- The errors of descriptors, SQL-02145 to SQL-02150, are given before the database is asked (`Executing::no_descriptor`, `ansi_set`, `ansi_describe`); a statement which ends with one changes no descriptor, but SQL-02149 marks it (`AnsiArea::unsure`) until the next good DESCRIBE.
- GET DESCRIPTOR with a VALUE above COUNT is "no data found" (10.2, 10-11); above MAX SQL-02147 speaks of it too (Database Error Messages 19, 154-7), so that is the point USQ124.
- The place-holders of a dynamic statement are counted against the host variables of USING before the answers or the database are asked (`not_one_for_one`; 10.2, 9-11, 9-22), so both refuse alike.
- `CURRENT OF` in any program of the source makes a cursor one FOR UPDATE (10.2, 3-16), which `WITH HOLD` must not be (3-11): refused before the run (`foreign_cursors`, crates/cobaltite-ir/src/sql.rs).
- RETURNING of a prepared statement goes the way of a static one (`returned_row`): the text gets `INTO` with a bind variable for each item of the INTO descriptor, whose `REF DATA` gets the value (`ansi_returned`).
- Each appearance of a place-holder in a dynamic block is a bind variable of its own (`bound_dynamic`; 10.2, 9-22). Where USING gives one host variable for several of them (6-14), those which the block only reads give none, as output values go to output host variables (9-22): by the text (`gives`), and for an argument of a call by its parameter, which the database is asked for (`raw_reads`; not in a block with host tables or cursor variables). The host variable takes the value of the one which is left, or of all where they have one (`one_value`). Two different ones are the point USQ125: before the block where its text gives both a value (`refuse_two_places`), else after it (`is_taken`), with a message which says that the block was executed.
- What has to be declared first in the source is looked at in the whole source, in the order of the text (`declared_before_use`, crates/cobaltite-ir/src/sql.rs), as the scope of the inline options is (`inline_options`).
- Each program makes its own table `CBL_PS<number>`, so that all rows run at the same time.
- The expected result is of the guide. Where two editions disagree the later one counts: ORA-01400 has SQLSTATE 23000 (19, Table 8-4), not 72000 (10.2, 8-26).
- What the precompiler has to refuse (a cursor declared twice, one used before its declaration, `THRU` in `WHENEVER`) is expected before the run, as there would be no program to run.

## 6. Refusals where a statement runs

| What | Row |
| --- | --- |
| `EXECUTE ... USING` with fewer or more host variables than place-holders: an error, but no page says which ([search](../docs/evidence/README.md#procobol-another-number-of-host-variables)) | PST-084, PST-096 |
| `EXECUTE ... USING` with one host variable for a place-holder which occurs twice in a block (point USQ123, as those above) | PST-240 |
| The same with `EXECUTE IMMEDIATE`, which has no USING; no level accepts USQ123 | PST-267, `another_number_of_host_variables_9_11_9_22_usq123`, `place_holders_without_using_usq123` |
| A host variable for several place-holders to which the text of a block gives a value (point USQ125), before the block runs | PST-262, PST-265, PST-275; accepted: PST-266 |
| The same for arguments of a call which come back with different values, after the block, whose uncommitted changes are rolled back as the program ends (3-14) | PST-272, PST-273, PST-274; accepted: PST-264 |
| No refusal: one host variable for place-holders of which the block gives a value to one only | PST-239, PST-269, PST-270, PST-271, PST-276 |
| GET DESCRIPTOR with a VALUE above WITH MAX (point USQ124) | PST-254; accepted: PST-263 |
| RETURNING into a descriptor with another COUNT (point USQ041), without `REF DATA`, or without `INTO DESCRIPTOR`; `INTO DESCRIPTOR` of a statement without RETURNING; more than one row; not yet: `FOR n`, a handle in `REF DATA` | PST-246 to PST-250, `returning_into_descriptor_10_17_10_18`, `ansi_arrays` |
| Use of a descriptor after SQL-02149, but DESCRIBE and DEALLOCATE ([search](../docs/evidence/README.md#procobol-descriptors-after-an-error)) | PST-256, `errors_of_descriptors_sql_02145_to_02150` |
| DESCRIBE OUTPUT with TYPE_CODE=ANSI at a database (search in [databases.md](../docs/using/input/databases.md)) | PST-106 |
| A text of a block longer than its CHARF host variable | PST-174 |
| OPEN of a cursor with MODE=ANSI, ANSI14 or ANSI13 which is open at another connection: SQL-02117 and SQL-02122 are both for it (Database Error Messages 19, 154-3; [search](../docs/evidence/README.md#procobol-a-cursor-or-statement-at-another-connection-sql-02117-and-sql-02122)) | PST-192 |
| PREPARE or OPEN at another connection where REQUEST BEGIN or END, or COMMIT with MODE=ANSI14 (USQ080), may have closed the cursor | `a_cursor_open_at_another_connection_sql_02122_154_3` |
| FETCH of a cursor whose OPEN executed a statement which is no query ([search](../docs/evidence/README.md#procobol-open-and-fetch-of-a-cursor-whose-statement-is-no-query)) | PST-197 |
| PREPARE of a unit of PL/SQL which does not compile (point USQ120) | PST-189 |
| A second EXECUTE or OPEN of a data definition statement (point USQ122); with MODE=ANSI the first one after COMMIT or ROLLBACK | PST-201, PST-210 |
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
