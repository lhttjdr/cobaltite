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

A row marked `defect` which holds in all ways fails its test, so a correction has to change the row. `.why` of a `defect` has the words expected of the refusal; a correction with other words changes that file too. `COBALTITE_STATEMENTS=PST12` takes only the rows whose id begins so. `<id>.err` is a text of a message: of the warning which `run` gives, or, with a `no` in the columns run, compiled and java, of the refusal where the statement runs; `.out` then has what was shown before it. For a `defect` with a `no`, `.err` is the present refusal and `.out` the result expected.

## 5. Decisions

- `.args` names a release where the releases differ, as for held cursors (PST-071 to PST-073); the last `--sql` counts. The other rows name none.
- Each program makes its own table `CBL_PS<number>`, so that all rows run at the same time.
- The expected result is of the guide. Where two editions disagree the later one counts: ORA-01400 has SQLSTATE 23000 (19, Table 8-4), not 72000 (10.2, 8-26).
- What the precompiler has to refuse (a cursor declared twice, one used before its declaration, `THRU` in `WHENEVER`) is expected before the run, as there would be no program to run.

## 6. Refusals where a statement runs

| What | Row |
| --- | --- |
| `EXECUTE ... USING` with fewer or more host variables than place-holders: an error, but no page says which ([search](../docs/evidence/README.md#procobol-another-number-of-host-variables)) | PST-084, PST-096 |
| DESCRIBE OUTPUT with TYPE_CODE=ANSI at a database (search in [databases.md](../docs/using/input/databases.md)) | PST-106 |
| A text of a block longer than its CHARF host variable | PST-174 |
| FETCH of a cursor WITH HOLD which ROLLBACK closed, from 11.2 on (point USQ077) | PST-072 |

## 7. Known limits

Not settled:

- Whether PREPARE already executes a data definition statement (PST-090), and what SQLCODE an unhandled NO_DATA_FOUND of a block gives (PST-171). The rows hold that the three ways do the same.
- The SQLSTATE of SQL-02145 to SQL-02149, which Table 8-4 does not have. The rows show the SQLCODE only.
- GET DESCRIPTOR with a VALUE above MAX: "no data found", as above COUNT (10.2, 10-11), or SQL-02147 (Database Error Messages 19, 154-7). No row.

Not covered by a row of this table:

- Cursor variables; CONTEXT and THREADS.
- CONNECT with ALTER AUTHORIZATION, SYSDBA or SYSOPER; AUTO_CONNECT (3-7, 3-8).
- COMMIT with COMMENT or FORCE.
- ORASTXTF 2 and 3, and the cache counters of the ORACA (8-19, 8-20).
- WHENEVER DO PERFORM with TIMES, UNTIL or VARYING (8-12); ASSUME_SQLCODE (8-28).
- FOR with GET DESCRIPTOR of DATA by value, and another array size than that of ALLOCATE (10-7).
