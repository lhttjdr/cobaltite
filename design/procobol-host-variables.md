# Pro\*COBOL: host variables, indicators, host tables, cursors and SQLCA

Cases: [cases/procobol-host-variables.tsv](cases/procobol-host-variables.tsv). Measurements: [probes/procobol-sqlca](probes/procobol-sqlca/README.md).

## Purpose and limits

What a static or dynamic statement of `EXEC SQL` sends from host variables, puts into them, and tells in the SQLCA and SQLSTATE, for `--sql oracle` with a database or with the answers of a description of the input.

- For the releases 8.0 to 26 of Pro\*COBOL. Page numbers are those of the Programmer's Guide 10.2 unless another one is named.
- Left to others: the types and sizes of binds in blocks of PL/SQL, descriptors (ANSI and SQLDA) but for what the SQLCA tells, LOBs, and OpenESQL, which shares the code.

## Parts

| Part | Does | Used by |
| --- | --- | --- |
| `crates/cobaltite-description/src/sql.rs` | the statement: sends (`host_value`), puts (`put_row`, `set_host`), ends (`tell`) | run, compiled |
| `sql/to_database.rs`, `sql/database.rs` | a statement for a database, as an `Answer` | run, compiled |
| `sql/oracle.rs`, `vendor/oracle`, `vendor/odpic-sys` | the database through ODPI-C | run, compiled |
| `sql/variables.rs`, `sql/interpreted.rs` | cursor variables; the interpreter of PL/SQL beside a database | run, compiled |
| `lib.rs` | reads the answers (`[[sql]]`: `rows`, `sqlcode`, `sqlwarn`, ...) | run, compiled |
| `CobolSql.java`, `CobolDatabase.java`, `CobolDescription.java` | the same rules in Java, the database through JDBC | Java |
| `crates/cobaltite-rules/unspecified/sql.toml` | the points no page settles | all |

## Data and states

- **Answer**: the rows of a statement, its `Ending` (SQLCODE, SQLSTATE, message, warnings, rows processed) and whether it is `from_database`. A database and a description of the input give the same form, so that one path puts and tells both.
- **Open**: a cursor, with the rows not fetched yet of an answer, `fetched` (the running total for SQLERRD(3)), and `stopped`: its last FETCH ended at a number too large.
- **Session**: the open and closed cursors, the prepared statements, and why something of the last statement is not known (`flags_not_known`, `cut_by_block`).
- **`uses`**: which fields of the SQLCA a program looks at. What is not known is refused only where the program looks.

## Steps

1. The host variables are read and converted, before anything is sent: a refusal here leaves the database as it was.
2. The statement goes to the database, or its answer is looked up. With a database the warnings of the client are taken with it (`Database::warnings`).
3. Rows are put one after another, the host variables of a row from the first to the last (`put_row`). It stops at the first which cannot be put: a NULL without an indicator (ORA-01405), a number too large (ORA-01455, ORA-01457, ORA-24353, ORA-24355, ORA-01426). What was put before stays.
4. An error of the database in a row of an array fetch arrives with the rows before it. They are put, and SQLERRD(3) counts them.
5. `tell` writes SQLCODE, SQLSTATE, SQLERRD(3), SQLERRD(5), SQLERRM and SQLWARN.
6. WHENEVER acts on what `tell` wrote.

## Decisions

- **The rows before an error are given** (7-6, 8-8). SQLERRD(3) has their number, of a FETCH the running total (8-6). An answer has them as `rows` beside a negative `sqlcode`, only for host tables. Measured: the client has them in its buffers.
- **Rows are fetched ahead as PREFETCH says** (5-13, 14-26), 1 by default from 8.1 on (`OracleOptions::rows_ahead`), so that an error or a warning of a row comes with the call which fetches its batch, as the client has it. Ruled out: always 0, which gives the error of the first row at FETCH while a program of Pro*COBOL has it at OPEN.
  - Taken from the statement OPEN: the options before it in the text hold (`Inline`, crates/cobaltite-ir/src/sql.rs).
  - A cursor which only FETCH into host tables reads, a query with a LONG or LOB column, SELECT INTO and cursor variables fetch nothing ahead.
  - Where the number is not told (a scrollable cursor, MEMFORPREFETCH, both kinds of FETCH, no FETCH in the program) nothing is fetched ahead, and only an error is the point USQ121 (`ahead_doubt`).
  - No registered point: 5-13 and 14-26 state that n rows come at OPEN, and the rows are fetched by the client and the database of Oracle, not by rules of Cobaltite. What is only measured (n + 1 rows in later batches, the NEXTVAL of rows which no FETCH gets, the statement which has the error of a later row) is told as measured in docs/using/input/databases.md.
  - **An OPEN with the error of a row leaves the cursor not open**: a FETCH or CLOSE after it is USQ077, whose message names PREFETCH (`ahead_failed`, by the name of the cursor with its runtime context). It is the error of a row when rows were fetched ahead, the database takes the text of the query (`describe`), and the error is none of the execution itself (`NOT_OF_A_ROW`). Ruled out: to open it again without rows ahead, which would execute the query and lock its rows twice.
  - **A cursor FOR UPDATE, as CURRENT OF makes one too, fetches nothing ahead**, whatever PREFETCH says (`rows_ahead`): PREFETCH only saves round trips (14-26), and a row given after the transaction ended contradicts 3-16. The database answers each FETCH, whatever ended the transaction. A FETCH into host tables reads the rows which it asks for. Ruled out: to raise ORA-01002 after the COMMIT and ROLLBACK which the program executes, as a COMMIT in a block or a procedure is not seen.
  - In Java such a cursor is a REF CURSOR which a block opens by dynamic SQL (`openedForUpdate`): executeQuery fetches the first row, a REF CURSOR none before the first FETCH and one with each (`oci-jdbc-2.txt`, `J8.java`). The driver has parsed the text before, so its errors keep their number and offset. A scrollable cursor stays with executeQuery, as a REF CURSOR does not scroll: the driver keeps its rows (`jdbc-12.txt`), so after the end of the transaction which the runtime sees a FETCH is ORA-01002 there, and after a block, CALL or ROLLBACK TO it is refused (`scrolledAfterEnd`).
  - Java has a buffer of its own (`Ahead`, crates/cobaltite-java/src/CobolDatabase.java), as JDBC fetches as many rows as it likes.
- **A number too large** (4-31, Table 8-4) is ORA-01455 for an INTEGER, which every binary item is, ORA-01457 for DECIMAL and the DISPLAY of type 91, ORA-24353 for the other types of DISPLAY, and ORA-01426 for COMP-1 (`too_large_for`); COMP-2 holds each NUMBER. The guides have no code; it is measured, with what is left in the item.
- **A text for a number** (4-31) is a number only from a column of characters. The cell of a DATE is a text too (`column_define`), which NLS_DATE_FORMAT can make all digits, so the type of the column decides, not the text.
  - `columns_of` asks `Database::columns` for the types after the query is open and before a row is fetched, where a host variable is numeric. A type which is not converted ends the statement there with ORA-00932, as the server refuses it by the types: also for a NULL, without a row, and before any host variable gets something (`oci-17.txt`). For a cursor that is each FETCH, not OPEN, and it leaves the cursor at its row (`oci-18.txt`). In Java: `columnsOf` with `columnTypes`.
  - `number_of_column` decides on each text, and `put_row` goes on with the number as with a NUMBER; ORA-03400 ends the statement as a number too large does (`Put::NoNumber`). In Java: `numberOfColumn`. Both do each line of crates/cobaltite-description/src/sql/texts-into-numbers.tsv.
  - A text comes as bytes in Rust and Java. A character which is not ASCII makes it no number, whatever it is; Java looks at the bytes, of which the lead byte of each such character is above X'7F'.
  - The decimal character of the session is asked for only where a text has a character which it can be (`with_decimal`).
  - Not known, so refused: the errors of a release before 23, and the forms and types which the probes do not have. The text of ORA-03400 has the name of the external datatype: SQLERRMC is not known after it.
  - Ruled out: taking the text wherever it looks like a number. A DATE would be stored where Oracle has ORA-00932.
  - A query whose first row has an error of its own, beside a column of such a type: Java has that error, as JDBC executes the query with its first row.
- **More decimals than the item has** are cut for INTEGER and DECIMAL (4-5), by whatever way the number comes (`number_for`, `host_number`), but a block; a scale of `EXEC SQL VAR` rounds (4-35).
  - A DISPLAY is five types (Table 4-6 on 4-12): only 91, `SIGN LEADING SEPARATE`, is cut; 152, 153, 154 (the `PIC S9(n)` without a SIGN clause) and 172 are rounded, a half away from zero (`rounds_decimals`, `without_decimals`). Measured with each type (`oci-13.txt`); a measurement of 91 says nothing of the others.
  - Ruled out: the digits which the client writes behind the item for a number below one unit (PHV-249). They destroy the item behind, and no program can rely on them.
- **The sign of a number which is 0 in the item**: a DISPLAY keeps it, a DECIMAL and an INTEGER do not (`keep_sign`). A number below 0 for a DISPLAY without a sign is ORA-24355 at a query; elsewhere refused (`needs_a_sign`), before its size is looked at. RETURNING is such another place, though it comes as a row (`changes_rows`).
- **COMP-1 and COMP-2 get the number of the client**, bit for bit (`as_oracle` in crates/cobaltite-runtime/src/floating.rs, `Cobol.asOracle` in Java). The guide does not tell which it is (4-5); the arithmetic gives each number of `oci-16.txt` and each FLOAT of the other probes.
  - The digits of base 100: the first 8 in groups of 4 from the last one, each group times the nearest double of its power of 100, added from the first group on. The 9th digit rounds, from 50 on, only where the first one is below 10. Beyond an exponent of 15, or below -15, the sum is made at that and multiplied with 100, or 0.01, to the 64, 32, 16, 8, 4, 2 and 1.
  - A COMP-1 is the nearest float of that double. No more than 9 of the digits count, so the cut number of `Value::Long` is enough.
  - Ruled out: the nearest binary number. 13929 of the 99999 numbers from 0.01 to 999.99 have another one, 1.9 among them.
- **NULL** fills a VARCHAR2 with blanks (4-8), though the client leaves the buffer as it was: the page is of Pro\*COBOL, the measurement of the client below it (`null_into`). `give_back` does the same for a block and CALL. A host variable which is sent as NULL and only read, or given to a parameter IN, gets nothing ("If a NULL is returned"): `raw_kept`, with the question of `raw_reads` to the database for an argument of a call. For a block or CALL with host tables or cursor variables the question is that of `table_reads`, a block which is not executed (`not_reached`, `without_cursors`). There an element goes in a CASE, as Oracle takes the element `(T(2))` in parentheses for a parameter IN OUT, though not the variable `(T)` (measured with Oracle Database Free 23.26.4). It is asked once for a host table, not for each element: the table is only read where each of its places only reads it, else each of its elements sent as NULL counts as returned. A cursor variable is SYS_REFCURSOR in the question, which a parameter of a strong type takes too (measured: [questions.txt](probes/procobol-calls/questions.txt)). Where the question does not compile, an argument counts as returned, except with a database for a `CALL` whose question has PLS-00204, as `DECODE`: then the parameter is not known, and the `CALL` is refused before it runs, with `CASE` as the remedy ([procobol-calls-and-nulls.md](procobol-calls-and-nulls.md#the-mode-of-a-parameter)). The interpreter of PL/SQL tells it itself, after the block ([procobol-calls-and-nulls.md](procobol-calls-and-nulls.md#only-read)).
- **A block rounds** what it gives to a DECIMAL or DISPLAY (`rounded_by_block`, before `give_back`), and CALL cuts. That the host variable is a NUMBER(p,s) in the block is inferred: 3-3 of the PL/SQL User's Guide 10.2 has the rounding of such a NUMBER, and the client shows both (`oci-11.txt`). Oracle ends the block with ORA-06502 where the rounded number is too large; here the statement has run, so it is refused ("does not fit into").
- **A DECIMAL of an SQLDA** whose format has fewer decimals than the number is the point USQ128 (`decimal_of_sqlda`): 11-14, to which 11-7 sends for the format, says that a scale rounds, 4-5 that a DECIMAL is truncated. SQLLIB is not measured, and a probe of the client cannot tell what SQLLIB passes to it. `unguaranteed` rounds.
- **A refusal comes before any host variable of the statement is set**, whichever item and row it is for. `put_row` and `oracle_put_row` run over all rows with `is_check` first, by the same code which then puts them, and end where Pro*COBOL stops: at a NULL without an indicator (ORA-01405) and at a number too large. `give_back` and the REF DATA of an ANSI descriptor do so too. The statement itself has run by then: a refusal for RETURNING, a block or CALL comes after its changes in the database, which the program has not committed. The messages name the number which Oracle gave, not the cut one.
- **A NUMBER of 39 or 40 digits** (SQL Language Reference 10.2, 2-10), as 1/3 and most quotients have, is a value of its own, `Value::Long`: `Decimal` holds 38 digits. It has the number cut to 38 digits and the text of all.
  - A numeric item takes the cut one: an item has at most 38 digits, and to cut twice is to cut once. Ruled out: rounding to 38 digits (2/3 would end in 7), and a second field beside `Value::Number`, which a caller could leave out without a word.
  - What needs all the digits is refused by `long_not_yet`. The bind of the PL/SQL interpreter takes the text.
  - What is a NUMBER is told by its 20 pairs of digits from the point, not by its length (`oracle_value`). Only rows and `sets` for Oracle can have one (`given_by_oracle`); other answers and ODBC keep 38 digits.
  - Java has the whole BigDecimal (`Value.longNumber`) and cuts it with `MathContext(38, DOWN)`.
- **Warnings only with SQLCODE 0**: the client hides ORA-24347 behind ORA-01403.
- **SQLWARN2** (8-9) with the row of a query. The client tells nothing for INSERT, UPDATE, DELETE, MERGE and CREATE TABLE ... AS SELECT (JDBC does), nor for CREATE MATERIALIZED VIEW (nor does JDBC), though 8-9 does not leave them out: the point USQ115 (`has_group_function`, the group functions of the SQL Language Reference; COUNT(*) and one with OVER are none).
- **SQLWARN3** for fewer host variables than columns (8-9). For more, 8-9 ("the lesser of the two") and the sample program on 9-17 (an error) disagree: the point USQ116.
- **SQLWARN5** for a static CREATE of a procedure, function, package or package body which does not compile (8-9, 6-16): ORA-24344 is a success with a warning. For other statements it is the point USQ120, after a block USQ115, as only SQLCODE and SQLERRM are to be relied on there (8-9).
- **SQLSTATE** 01000, the class of warnings of Table 8-4, beside SQLWARN3, 4 or 5 alone.
- **UPDATE and DELETE without WHERE**: 5-8 and E-66 have a flag, 8-9 has none for it, and the client gives no ORA-24348: the point USQ115, at the statement and at its PREPARE. With the release 8.0 it is SQLWARN4 (8.0.5, 9-25).
- **Only the flags in doubt are marked** (`FlagsInDoubt`, `mark_not_known_part`), so that a look at SQLWARN1 goes on, in `run`, compiled programs and Java.
- **`vendor/odpic-sys`**: ODPI-C drops the warning of a fetch, so its `dpiOci__stmtFetch2` keeps it. It also drops the error of FETCH LAST, and gives a row which is still in its buffer without asking the database; both are corrected, as 3-16 wants ORA-01002 there. Ruled out: asking the database again for NULLs, which is another statement.
- **Java**: JDBC throws ORA-24344 of a block as an error, and has the error of the first row at the execution. The runtime tells both as OCI does. Where it reads rows of a query with a group function through DBMS_SQL, no warning is told: SQLWARN2 is then the point USQ115.
- **NULL and no row**: 4-18 and 5-11 leave the host variables open. They keep their values, as the client leaves them.

## Groups, indicators, FOR and forms of host variables

The rules for PHV-268 to PHV-404 and PHV-406 to PHV-411. "PCB-" is a message of the precompiler in Database Error Messages 10.2, 55-5 to 55-14; the books of 8.1.5 to 11.2 have the same ones, 8.0.5 has them without PCB-00238 to PCB-00240, and those from 12.1 on have no such chapter.

- **Where a group may be**: in INTO of SELECT and FETCH and in VALUES of INSERT (4-17), `group_allowed` in crates/cobaltite-ir/src/sql.rs. PCB-00204 forbids every other clause, so WHERE, SET, a select list, an expression, a call in a block, CALL, USING, CONNECT, PREPARE FROM and EXECUTE IMMEDIATE have none.
  - INTO of RETURNING, VALUES of MERGE and the statements of a block are the point USQ137. Ruled out: to accept them by the words "INTO or VALUES clause" of PCB-00204, as the message is older than RETURNING and MERGE and grants nothing.
- **How it is sent**: `:G` is replaced by `:G.K, :G.V` ("the semantics of substituting the group item with elementary items", 4-17), once, when the program is read (`with_items`): `Sql::substituted`, which `Sql::sent` gives to the database, to CALL and to the interpreter of PL/SQL. Messages, records and answers keep the text of the program. Literals, comments and quoted names stay.
  - The host variables are those of the syntax tree, not what the text looks like, so the colon of `JSON_OBJECT('id' : UPPER(NAME))` is none and a name can be on two lines (PHV-402). The indicators of a replaced group are left out of the text; the host variables have them.
  - The query of a cursor has the same: DECLARE makes `substituted` of `Query::Text`, which `Query::sent` gives to the database at OPEN (PHV-406). A group is refused there, so only names are put together.
  - The check for characters other than ASCII (`text_in_nls_lang`) reads the sent text, of a statement and of a query, so a name on two lines which is not ASCII is no text for the database (PHV-407).
  - The n-th use of a name in the text takes the n-th host variable of that name, as two FILLERs have one name, and one item can have an indicator at one place only (PHV-400).
- **Which items it has**: those one level below, without what redefines another (2-13), with FILLER (2-12, inferred). A VARYING item and, with VARCHAR=YES, a group of two items of level 49 are one value (4-17, 4-21). Any other group in it is refused (PCB-00203), a table in a table of groups too (PCB-00238). The remedy in the message is a host variable: the whole table only where `is_whole_host` takes it, else a table which is in no other (PHV-408, 409).
- **Its indicators**: a group, or a table of half-words, for the first items (4-20, PCB-00202); for a group with tables only a group of tables (7-4, PCB-00201); for a table of groups a table of groups, or one elementary table (7-16). With that one, a row which is sent with an indicator below 0, or whose columns give different ones, is the point USQ139 (`Host::shares_indicator`), as no page tells which column the element is of. An indicator is a signed integer of 2 bytes (4-18, PCB-00229). A single item (4-20) or, for tables, one table (7-4) is refused.
- **`:V :I`** is an indicator wherever `:V:I` is (4-19), with blanks, a new line or a comment between them. In a prepared text nothing is joined: it is the program's own.
- **FOR**: its host variable is no place-holder of the statement. `for_of_pro_cobol` of the runtime takes its number once, at the start of the statement, and the rest of the code has a constant. It stands before INSERT, UPDATE, DELETE, EXECUTE, FETCH and OPEN (7-12) and statements of descriptors (10-7).
  - A literal is accepted from release 8.1 on with the remark `lint.sql.for-literal`, which names 7-13, where `FOR 25 INSERT` is illegal: the syntax of each statement has `integer` (E-23, E-30, E-34, E-40, E-53, E-64), and 10-7 has `FOR 20 FETCH`. Before a statement of descriptors there is no warning. In release 8.0 both the syntax and the text have a host variable only, so it is refused.
  - Above the smallest table the table counts (E-24, E-35, E-42, E-65); 7-13 asks the program to make sure that this does not happen, and forbids nothing. For EXECUTE, and OPEN which executes, it is inferred from "limits the number of times" (E-30).
  - OPEN of a query has no FOR: "can only be used when the OPEN is equivalent to EXECUTE" (E-52). A static query is refused when the program is read, a prepared one at the OPEN.
  - Without tables the statement is executed once, whatever the number above 0 is, as FOR limits how often it is executed only if its clause "contains array host variables" (E-30, E-41).
  - Of 0 no row is processed (8.0.5, 10-12). What the SQLCA has then is the point USQ138, met where the program looks at it, or at the statement where WHENEVER looks (`executes_none`). An OPEN is refused at every level. Below 0 is refused from 8.1 on (7-13), and is as 0 in the release 8.0, whose sentence has both.
  - With RETURNING and tables it is not there yet: no page tells where the values of several executions go.
- **No host variable of Pro\*COBOL**: an item with a subscript outside a block (7-3), an item of a table of groups by itself (PCB-00240), PIC A and an edited item (4-16), a binary item with decimals (4-13, PCB-00209). Refused when the program is read, with the page and the remedy, so also in a paragraph which is never reached.
- **check, lint and graph** go by the same rules for all rows of this section, which PHV-401 stands for:
  - `check --for run`, `compile` and `java` tell each form that is refused when the program is read, at its line, with the text of the run or the code of its point; a program of accepted forms has none (`groups_and_for_of_pro_cobol_4_17_7_13_usq137`). What is only known at the statement, is told by the run: FOR of 0 (USQ138) and below 0, `FOR :n OPEN` of a prepared query, and the value of an indicator (USQ139).
  - The graph has a `USES` edge with access `read` to a group in VALUES and to its group of indicators, as the statement names them, and to the host variable of FOR. A write of an item of the group reaches the statement, as the graph counts storage (the same test).
  - lint has one rule here, the literal in FOR (`a_literal_in_for_is_a_remark_7_13_e_40`).

### JUSTIFIED, by release

**From release 8.0.5 to 11.2 an item with JUSTIFIED is no host variable; from 12.1 on it is one, and 1.8 takes it (its messages do not have the number).** PCB-00214, "JUSTIFIED clause not allowed for host variable": "A variable declared with a JUSTIFIED clause was used in a SQL statement or embedded PL/SQL block". The release notes of 12.1 have "Pro\*COBOL non longer returns PCB-S-00214 when JUSTFIED clause is used with host variables (9266470)", as those of 12.2 to 23 do.

- **Where**: `refuse_justified_host_variables(model, &options.oracle)` of `semantics/src/pro_cobol.rs`, called behind `refuse_host_variables_in_copybooks` where 800 ≤ `release` < 1201 (`release_of` gives 800 for 8.0.5, 801 for 8.1.5 to 8.1.7, 108 for 1.8), so that run, compiled programs, Java, check and lint tell it before anything runs. `ir/src/sql.rs` has no rule. The graph is made as for a program which is not refused, and tells no refusal, as for one of COPY (PHV-420).
- **Which names**: each reference with `is_host_variable`, in any SQL statement or block, the query of a cursor included, as `OPEN` sends its host variables and does not name them (PHV-424). Left out are three kinds, by the node around the name and by no list of another rule:
  - below `varStatement` or `arraylenStatement`: `EXEC SQL VAR A IS …` or `ARRAYLEN A (…)` alone uses no value of A; ours, PHV-432. `is_declaration` is not the test: it has `DECLARE CURSOR` too;
  - the name of an SQLDA, which is no host variable. That is a name in `descriptorName` without a colon, where the reference is the node `descriptorName` itself, and one with or without it below `describeOracle` and `describeInto` (`DESCRIBE … INTO SEL`, short form `DESCRIBE S INTO :SEL`; PHV-442). A name with a colon in any other `descriptorName` is that of a descriptor of ANSI dynamic SQL, `{:desc_nam | string_literal}` of ALLOCATE, GET, SET and DEALLOCATE DESCRIPTOR and of USING and INTO DESCRIPTOR: "The descriptor name, desc_nam, is a host variable" (11.2, 10-2), so it is asked (PHV-441).
- **Which entry**: an item is refused if its own entry has `justifiedClause` (JUSTIFIED or JUST, with RIGHT or without) and `copy_of` is empty. What is in an item of a type, or of SAME AS, is a copy with the node of the type or the other item, and is not described with the clause itself (PHV-426).
- **A group which stands for its items** ("the semantics of substituting the group item with elementary items", 11.2, 4-17) is asked for each item one level below, with FILLER, but not one which redefines another (ours: 11.2, 2-13 only says that Pro\*COBOL issues no warning or error when one INTO uses both a group item and its redefinition). A group which is one value is not asked for its items:
  - a VARCHAR: two items which are both varying parts, or two items of level 49 with VARCHAR=YES (the test of `values_of_group`, as `Texts::is_varying` has it); without that option they are two items (PHV-429). `PIC X(n) VARYING` has the clause at its own entry; for the other form see [below](#justified-at-the-text-of-a-varchar-of-level-49);
  - a group with a type of `EXEC SQL VAR`: an item to which the name of a `varStatement` with `externalDataType` leads, in the program of the SQL statement or one around it, as `external_for` of cobaltite-ir finds it. A VAR in a contained program is not seen from outside, and `VAR G CONVBUFSZ (20)` gives no type: G is its items then (PHV-440).
- A GLOBAL item is that of its own program, also where a contained program uses it (PHV-433). Each entry is told once in a source, at its first use.
- **The message**: `A cannot be a host variable of Pro*COBOL 11.2 in SELECT, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): use an item of its own without the clause in the SQL statement; MOVE A to it before a statement which reads it, and after one which fills it MOVE its text to A, if there is a row and no NULL (docs/using/input/sqlca.md#justified-host-variables)`.
  - The item is named as its entry has it, with the group which holds it behind OF: `A OF G` for `:G` and for `:G.A`. An item without a name is `FILLER OF G`.
  - Behind `in` stands the first word of the statement in capitals: `SELECT`, `INSERT`, `DECLARE` for the query of a cursor, `EXECUTE` for a block.
  - Where the SQL names the group, what to do is another, one for all groups: to [describe its storage a second time](#justified-at-the-text-of-a-varchar-of-level-49) (PHV-425, PHV-460).
- **The book in the message** is that of the release where the number stands in it (`book_of_pcb_00214`, one table):

| Release | Named |
| --- | --- |
| 8.0.5, 8.1.5, 8.1.6, 8.1.7, 9.0, 9.2, 10.2, 11.2 | Database Error Messages of that release |
| 10.1 | `Database Error Messages 9.2 and 10.2, before and after it`: inferred, as the book of 10.1 here does not have the number |
| 11.1 | `Database Error Messages 10.2 and 11.2, before and after it`: inferred, the same |

- **One reason for each entry**: where USR013 or a COPY refuses the entry already, this says nothing of it, as the precompiler does not read the clause then. Another entry of the same group is told by itself: `:G` with N from a copybook and A with JUST has two messages (PHV-431).
- **Not refused**: an item no SQL uses; one in a group of which the SQL uses another item; a level 66 over such an item, an item or a group of a type with the clause, and one with SAME AS, whose own entries do not have it (ours: PCB-00214 speaks of the variable which is declared with the clause, and no page of Pro\*COBOL has types); a parameter of `WHENEVER … DO CALL`, which the precompiler writes into a `CALL` (8-12, 8-13; PHV-426); OpenESQL, Db2 and HiRDB; release 1.8, whose messages do not have it (Oracle7 Server Messages 7.3, chapter 4, "Precompiler Messages").
- **From 12.1 on** the text is at the left of the item with blanks behind it (PHV-137). The release notes allow the clause; the place of the text is inferred from 4-4 and 4-24.
- **Not yet**: a VARCHAR of two items of level 49 to which `EXEC SQL VAR` gives a type, with JUSTIFIED at its text (PHV-452).

**What to do**, each form run in MF, IBM and GnuCOBOL. `A` is `PIC X(5) JUSTIFIED`. The indicator is that of the program: it stays as it is, and where there is none, none is added.

| The SQL | Item for it | Before | After |
| --- | --- | --- | --- |
| reads A: VALUES, WHERE, IN, USING, PREPARE FROM, CONNECT, also in a block or CALL (PHV-434, 435) | `A-SQL PIC X(5)` | `MOVE A TO A-SQL`: the same characters, blanks in front included, and the same datatype, so a CHAR column is compared blank-padded as before (4-23, 4-24). For a cursor before the OPEN | |
| fills A: INTO of SELECT and FETCH (PHV-428, 439) | `A-SQL PIC X(5) VARYING` | | with SQLCODE 0: spaces to A, then, if the indicator is not below 0 and A-SQL-LEN is above 0, `MOVE A-SQL-ARR (1:A-SQL-LEN) TO A` |
| a block or CALL which fills A, or an IN OUT parameter (PHV-435) | the same | `MOVE A TO A-SQL-ARR`, `MOVE 5 TO A-SQL-LEN`: the length is to be set before a block (11.2, 6-1) | the same |
| reads A in one place and fills it in another | one item for each | as each | as each |
| a host table (PHV-436) | a table of it | for each element | for each element of the rows which came: up to SQLERRD(3) after a SELECT, with SQLCODE 0 or 1403, which comes with the last rows; after a FETCH SQLERRD(3) less its value after the last FETCH of the same cursor, 0 after the OPEN, as it counts all rows of that cursor (7-6) |
| a group which the SQL names, also a VARCHAR of level 49 (PHV-456, 460 to 463) | its storage described a second time without the clause: the text is at the left, as at 12.1 | | |
| the same, with the text at the right (PHV-437) | a second group with storage of its own, whose item in the place of A has no clause | MOVE of each item, also before INTO, so that one which gets a NULL keeps its value; a number needs a value before it, and a VARCHAR is moved as one group | MOVE of each item |

- **What A has then**: a text at the right; one of full length whole; for an empty text spaces; without a row, after an error, and where a block or CALL leaves it, what it had. A NULL without an indicator is SQLCODE -1405, as before.
- **Beside the place of the text, a NULL with an indicator is the one value for which A differs from before**: spaces, where the item itself kept its text with PICX=CHARF, the default, and got blanks with PICX=VARCHAR2 (4-4, 4-8). A program which needs the old text puts the indicator into the first test, `IF SQLCODE = 0 AND A-IND NOT < 0` (PHV-439).
- **A CHAR column comes with its blanks**: A-SQL-LEN is 5 for "AB   ", and the text stays at the left (PHV-428). `RTRIM` in the query takes them away.
- **What is said of A elsewhere goes to the new item**: `EXEC SQL VAR` and `ARRAYLEN`, and the Declare Section with DECLARE_SECTION=YES.
- **Why VARYING**: `MOVE A-SQL TO A` of two items of 5 characters moves the blanks behind the text too, and the text stays at the left (PHV-428). It is not for what is only read: a VARCHAR is compared without padding. **Why the tests**: a MOVE by the length alone stops for a NULL, an empty text and without a row, as `A-SQL-ARR (1:0)` is no part, and behind a NULL it has the text of the row before.

### JUSTIFIED at the text of a VARCHAR of level 49

**With VARCHAR=YES, two items of level 49 are one VARCHAR also where the text has JUSTIFIED: a host variable from 12.1 on, without a version and in 1.8, and PCB-00214 from 8.0.5 to 11.2.**

- The format of the implicit VARCHAR is `nn data-name-1`, `49 data-name-2 PIC S9(4) COMP`, `49 data-name-3 PIC X(length)` (Programmer's Guide 10.2, 4-21; 12.1, 4-22). That the clause does not make it another group is ours: no page shows it with the clause, and the release notes of 12.1 speak of host variables without an exception (bug 9266470).
- SQL uses the bytes of the text and its length, as without the clause. It gets the first characters, as many as the length says, "counting any spaces" (12.1, 4-25), so blanks which a MOVE put in front are sent. A text which comes is at the left with blanks behind it (PHV-137), and the length is set.

**Semantics** (`semantics/src/pro_cobol.rs`), in `refuse_justified_host_variables`:

1. `implicit_varchar(items, group, options) -> Option<(ItemId, ItemId)>` is new: the length and the text of a group of level 48 or less with exactly two items, both of level 49, where `options.varchar` is set. `values_of_group` asks it in the place of its own second test; its result stays as it is.
2. The values of a statement are the item used and, unless it has a type of `EXEC SQL VAR`, those of `values_of_group`. This is what is there.
3. Behind **each** of these values comes, where it is an `implicit_varchar` without a type of VAR, its text. So the text is asked where the SQL names the VARCHAR (PHV-447) and where it names the group which holds it (PHV-449); to return the items of level 49 from `values_of_group` would find only the first. The test for a type (`has_type`) becomes a closure of the item, as it is asked for the value inside a group too (PHV-452).
4. The text is asked only where the two items make a VARCHAR in the lowering but for the clause. Otherwise the statement is refused in every release as not supported, and so would be what the message of PCB-00214 says to do (PHV-454). That is:
   - the text has a picture of `Category::Alphanumeric` or `Category::Alphabetic`, which with the clause is `Kind::RightText`; not PIC N, PIC G or an edited one, no number as PIC X(5) COMP-5 is, and no table;
   - the length is an integer: USAGE INDEX and SQL-CONTEXT, the two of which `kind_with_any_characters` of the lowering makes a `Kind::Number` without asking `is_number`; or `Program::is_number(length)`, which the analysis and the lowering share and which has PIC X(2) COMP-5 and BINARY-SHORT too, no COMP-1, COMP-2 or `Category::ExternalFloat`, and a picture, if it has one, of scale 0 and without BLANK WHEN ZERO; no table. Not PIC X(2) or S9(3)V9 COMP.
5. All other conditions hold as for any item: its own entry has the clause and `copy_of` is empty (PHV-451), one reason for each entry (PHV-457), told once in a source (PHV-448).

**The message** is made by `said_of_justified`, whose `by_group: bool` becomes `Option<ItemId>`: the group which the SQL names where the entry told is not that item, else `None`, with the words as they are. With `Some(group)` the words after `on):` are new, the same for an item of a group and for the text of a VARCHAR:

`A-T OF A cannot be a host variable of Pro*COBOL 11.2 in SELECT, as it is described with JUSTIFIED (PCB-00214, Database Error Messages 11.2; allowed from 12.1 on): describe the storage of G a second time without JUSTIFIED (REDEFINES; for a table or a record of a file see docs/using/input/sqlca.md#justified-groups), and use that group in the SQL statement`

This is for `:G`, which holds the VARCHAR A; for `:A` it is `the storage of A`. The group always has a name, as the SQL names it.

**The message writes no entry**, as how an entry is redefined depends on where the group stands. The guide has the ways, each valid by the pages of IBM and of Micro Focus, whose own extensions it does not use:

| The group which the SQL names | Way | Enterprise COBOL 6.4 Language Reference | Micro Focus (ED 7.0 en) | Row |
| --- | --- | --- | --- | --- |
| has no OCCURS | the second one right behind it with REDEFINES and the same level number, without VALUE | p. 225, 226 | HRLHLHPDF40K | PHV-456, PHV-460 |
| has OCCURS | REDEFINES of the group around it | "data-name-2 cannot contain an OCCURS clause", p. 225 | HRLHLHPDF40K: the same; allowed as an extension | PHV-461 |
| is a record of level 01 of the FILE SECTION, or a table in one | a second record without REDEFINES | "the REDEFINES clause must not be specified", p. 226 | HRLHLHPDF40K: the same; allowed as an extension | PHV-462 |
| is a table of level 01, or in a group without a name | the table goes into a group with a name, then as a table | OCCURS not at level 01, p. 201; data-name-2 is a name, p. 225 | HRLHLHPDF40F: the same; allowed as an extension | PHV-463 |

- **Why it is a host variable**: "You can use the COBOL REDEFINES clause to redefine group or elementary items", with a group among the examples (Pro\*COBOL Programmer's Guide 8.0.5, 3-7; 11.2, 2-13). PCB-00214 is about the variable declared with the clause, so the other description has none.
- **One way for all items of the group**: an item with JUSTIFIED beside the VARCHAR has the same words (PHV-449, PHV-460), and an item needs no name.
- **EXTERNAL** stays with the first (p. 226), **GLOBAL** is written for each, and a group which redefines another gets a second one which redefines that other one, as Micro Focus asks for the name of the first entry of the storage (HRLHLHPDF40K).
- **What it gives** is what 12.1 gives, in every case: a text, an empty text, NULL with and without an indicator, no row, an error, a cursor, a block (PHV-456 beside PHV-443), as both are one storage and nothing is moved.
- **Ruled out**, each tried:
  - MOVE of the text alone leaves the length as it was;
  - MOVE of a second group as a whole is no form for a table, and gives wrong data where another item of it was made VARYING;
  - MOVE item by item stops at a number which has no value yet, before the first SELECT.

**Lowering** (`ir/src/sql.rs`): `varchar()` takes `Kind::RightText` as it takes `Kind::Text`, where `self.oracle.is_some()` and `self.external_for(item.program, id)` is none.

- `group_allowed` has the same question for its hint "with the precompiler option VARCHAR=YES it is one VARCHAR": it is asked of one function, `is_varchar_text(kind)`, which has `Text`, and `RightText` for Pro\*COBOL (PHV-455).
- `varying_var` stays: a type of VAR with JUSTIFIED at the text is refused as before, `not supported: A` for a type of fixed length and USQ054 for VARCHAR, VARRAW and the LONG ones (PHV-452). Without the second condition such a group would run at 11.2, where semantics does not ask it.
- At 11.2 the lowering does not come to the statement, as semantics refused it. Only a text with the clause of a type or by SAME AS does, and runs, as other items of a type do (PHV-426, PHV-451).
- The runtime needs no change, in Rust and in Java: `give_as` makes `RightText` a `Text` for Pro\*COBOL, and what is sent is read as bytes (`host_sent`, `host_text`, `external_data`).

**check, lint and graph**: check and lint tell the refusal at 11.2, once. The graph is that of 12.1 and tells no refusal: the statement USES A (write) and DEFINES_INTO A-L and A-T (PHV-458).

**OpenESQL, Db2 and HiRDB** keep `not supported: A`: their pages were not asked for the clause (PHV-453).

**Affected**: no program which ran. Each of these was refused in every release, with `not supported: A`, or `not supported: G` where the SQL names the group around it. The message of PCB-00214 for an item of a group has other words after `on):`.

**Tests**: PHV-443 to PHV-457 are cases `phv-443-…` of `host_variable_cases.txt`, each in Micro Focus, IBM and GnuCOBOL unless the row names others, by run, compiled, Java, check and lint; the case `phv-429-level-49` goes. PHV-460 to PHV-463 are there too; the FILE SECTION of PHV-462 is in a called program, as the first lines of a case have the WORKING-STORAGE SECTION. The cases of PHV-425 (into, values, filler), PHV-429 (two items), PHV-431 (both) and PHV-440 (inner, type of an item, CONVBUFSZ) get the new words.

- The guide has a seventh block in its part, the last one. `guide()` gives it as `varchar.data` and `varchar.code`, and a case of PHV-456 is written with them. `the_guide_in_three_languages_pcb_00214` compares it as the others.
- PHV-458 is in `the_graph_is_that_of_12_1_pcb_00214`, with the case of PHV-447: the test writes the `--precompiler-option` of a case as `precompiler-options` into its `cobaltite.toml`, and for this case looks for the edges the row names.
- PHV-459 is a program of its own beside `hostjust.cbl` in `tests/oracle`, with the database by run, compiled and Java.

### Valid programs which look like a refused one

They go on running; each has a row "must go on".

| Looks like | Is | Rows |
| --- | --- | --- |
| a group in WHERE, SET, a block or USING | a VARCHAR (VARYING, or level 49 with VARCHAR=YES); a group with a type of `EXEC SQL VAR`; a pseudo-type such as SQL-CURSOR; an SQLDA | PHV-316 to PHV-318, PHV-320 |
| a group in WHERE | an item of it, `:G.K` | PHV-319 |
| `:T(1)` | an element of a PL/SQL table in a block, static and prepared | PHV-377 |
| `:N (1)` | `:N (+)`, `:N-(K)`, `IN (:A, :B)`, `SUBSTR(:V, 1)` | PHV-375, PHV-376 |
| `:V :I` | `:A := :B`, `:N..:K`, the alias in `SELECT :K A` | PHV-365, PHV-366 |
| FOR before a statement which has none | FOR with descriptors, with a prepared block, with a prepared MERGE | PHV-324, PHV-331, PHV-337 |
| PIC A, an edited item | PIC A in a group that is not used in SQL, a PIC X which redefines it, a signed DISPLAY, an edited item used by COBOL only | PHV-383, PHV-387 |
| a scaled binary item | COMP-3 or DISPLAY with V, `S9(4)V COMP`, a buffer of an SQLDA | PHV-390 |
| `:A`, a VARCHAR whose text has JUSTIFIED | the same from 12.1 on; the storage described a second time without the clause at 11.2; a text of a type | PHV-443 to PHV-446, PHV-451, PHV-456, PHV-460 to PHV-463 |
| all of these | the same forms for OpenESQL, Db2 and HiRDB, which share the code | PHV-321, PHV-351, PHV-391 |

### What only a measurement tells

- With Oracle Database Free: whether a text with `:A :B` side by side is taken (PHV-367), the errors for a group with too few or too many items (PHV-271), the offset of a parse error behind a replaced group (PHV-301).
- Not with it, as SQLLIB decides and not the database: what the SQLCA has after FOR of 0, which column an elementary indicator of a table of groups is of.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| the flags of SQLWARN in doubt, and SQLSTATE after a block which compiled something with errors, where the program looks at them | `flags_in_doubt`, `tell` | USQ115 |
| more host variables than columns | `put_row`, before a host variable gets anything | USQ116 |
| the FETCH after one which ended at a number too large or a text which is no number | `after_a_stop`, before the FETCH | USQ117 |
| FETCH or CLOSE after an OPEN which had the error of a row fetched ahead | `not_closed`, before anything is sent | USQ077 |
| an error of a row where the number of rows fetched ahead is not told | `ahead_doubt`, at the FETCH | USQ121 |
| a NUMBER of 39 or 40 digits into characters, NUMBER, VARNUM or a hexadecimal COMP-1 or COMP-2 | `long_not_yet` | none: not supported yet, 4-5 and 4-8 say what they get |
| a number with more decimals than the format of a DECIMAL in an SQLDA | `decimal_of_sqlda`, before a buffer gets anything | USQ128 |
| a number below 0 for DISPLAY or COMP-3 without a sign | `too_large_for` | none: 4-12 only lists the datatype |
| rows beside an error in an answer, without host tables | `answered` | none: a wrong description |
| a text cut without an indicator with MODE=ORACLE and DBMS=NATIVE | `cut_refused` | none: 4-20 against 5-5 |

## Known limits

- A row with the state `defect` is not right yet; there is none now. Each has a program in `apps/cobaltite-cli/tests/oracle-defects`, and `defects_with_the_database` fails when one is right, so that its row is changed.
- Rows of Java through DBMS_SQL (a JA16SJIS database) tell no warnings.
