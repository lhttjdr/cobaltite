# Prepared CALL, and host variables which a block only reads

## Purpose and limits

Two questions of Pro\*COBOL: what a `CALL` of dynamic SQL gives back, and which host variables of a block or `CALL` count as returned, so that a NULL fills a VARCHAR2 with blanks or is ORA-01405. For blocks and `CALL`, static and prepared, run by a database, by the interpreter of PL/SQL and by the answers of a description. Not here: host tables of a prepared `CALL`, what comes back into a descriptor, and the other precompilers.

- Cases: [cases/procobol-calls-and-nulls.tsv](cases/procobol-calls-and-nulls.tsv).
- Users read [databases.md](../docs/using/input/databases.md), [sql.md](../docs/using/input/sql.md) and [sqlca.md](../docs/using/input/sqlca.md#texts-and-null-in-host-variables).
- What a returned value does to its item: [procobol-host-variables.md](procobol-host-variables.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-description/src/sql.rs` | `gives_back(text)`: a block (`is_plsql_block`) or a text whose first word is `CALL`. `to_the_database`: who executes a statement. The arms of `answered` with `dynamic_block`: the `sets` of an answer and of a database |
| `crates/cobaltite-description/src/sql/database.rs` | `bound_dynamic`: the place-holders of a prepared text. `Database::read_binds` and `Database::parameters_of_call` |
| `crates/cobaltite-description/src/sql/to_database.rs` | `ExecuteImmediate`, `ExecutePrepared`: the binds and what comes back. `raw_reads`, `table_reads`: the one question "is it only read"; `joined`: what the interpreter tells after the block. `mode_of` asks for one bind of a `CALL`, `only_read_by_call` for all of a descriptor. `raw_kept`: such a one gets nothing |
| `crates/cobaltite-description/src/sql/interpreted.rs`, `crates/cobaltite-plsql/src/run.rs` | The interpreter: both new answers, from `bind_use` |
| `crates/cobaltite-java/src/CobolSql.java`, `CobolDatabase.java` | The same rules, without the interpreter, which Java refuses. `CobolDatabase.isPlsql` is `gives_back`; `modeOf` is `mode_of`, for `rawReads`, `readsEmpty` and the parameters of a `CALL` |
| `crates/cobaltite-description/src/sql/lob.rs`: `locators_of_session` | Counts a prepared `CALL` as one which sets its host variables already |

`run` and compiled programs share the code. `check`, `lint` and the graph take each host variable of `USING` of a prepared block or `CALL`, by `EXECUTE` and by `OPEN` (11-25), as "set or used"; those of a query's `OPEN` are only read, and none of this is asked of the description.

## A prepared CALL

A `CALL` in the text of dynamic SQL is the `CALL` of EXEC SQL: "the concepts presented earlier for the embedded PL/SQL block hold true for the CALL statement" (Pro\*COBOL Programmer's Guide 10.2, 6-16), and what a prepared block gives goes to the host variables of USING (9-22).

1. **Who executes it.** `to_the_database` for `ExecutePrepared` and `ExecuteImmediate`: with `plsql = "interpreter"` also a `CALL`, as `parses_at_prepare` has it. With `plsql = "mock"` and `connect` it stays with the database. An `OPEN` of such a statement is an `ExecutePrepared` already (`executed_by_open`).
2. **Its place-holders.** `bound_dynamic` leaves `INTO :B` of a `CALL` in the text (`into_stays`), so that it is a place-holder, as `binds` counts it for DESCRIBE. `INTO` of a query is still left out.
3. **Before it runs**, for `gives_back(t)` where the code asks `is_plsql_block(t)`: `refuse_two_places`, the names of USING (`of_using`) and `raw_reads`. In Java `refuseTwoPlaces` and `rawReads` of `ExecuteImmediate` and `ExecutePrepared` in `CobolSql.fromDatabase`.
4. **A descriptor**, also in `OPEN`, which is an `ExecutePrepared` then. A block with one is refused as before. For a `CALL` each bind is asked with `mode_of`. All are `In`: it runs. One is `Gives` or `Unknown` (with a database, also where the text has a function which only SQL has): refused, and nothing runs. `NotCompiled` (a database question, or the interpreter where the text has a function which only SQL has): it runs, as the database or the interpreter refuses it with its own SQLCODE; if it succeeds all the same, step 5 of [the mode](#the-mode-of-a-parameter).
5. **After it**: `sets`, as for a block, and no longer `compiled`. A number is cut and not rounded (`rounded_by_block` leaves out `CALL`).
6. **Answers.** `sets` is allowed for it, also for an element of a host table. With host variables or a descriptor in USING it needs an answer of its own. `other-sql` may answer where it has no place-holders, and where USING has a host table, as such programs run with it today.

The places which ask `is_plsql_block` and stay: the semicolon at the end and binds by name (`bound_text`), host tables (6-13 is of blocks), SQLERRD(3) (`oracle_count`, 1 for a block, USQ119 for `CALL`).

### The mode of a parameter

`mode_of` answers for one bind, in this order. Java has the same steps in `modeOf`.

1. **The text first** (`gives`). `Not`, as in `UPPER(:A)`: `In`. `Surely`, as in `INTO :B` of a function: `Gives`. Only an argument of a routine (`Perhaps`) is asked.
2. **The question**: the database compiles, and does not execute, the block of the `CALL` with an expression in the place of the bind (`compiled_only`). It compiles: `In`. ORA-06550 with PLS-00363, "expression cannot be used as an assignment target": some argument is one, this bind or another, as the literal in `CALL P(1, :A)`; step 4 tells which. ORA-06550 with PLS-00204, "function or pseudo-column ... may be used inside a SQL statement only" (Database Error Messages 19), as `DECODE`, `DUMP` or `VSIZE` (measured, `docs/evidence/plsql.md`): the text has a function which only SQL has; the `CALL` of SQL takes it, and the block of the question tells nothing of the parameter: `Unknown`. It cannot be asked, as the text is too long: `Unknown`. An error which is not ORA-06550 is the statement's, as now. Parsing the `CALL` itself is no such question: `DBMS_SQL.PARSE` takes a literal at a parameter OUT, a name which is not there and a wrong number of arguments (measured: `design/probes/procobol-calls/call-parse.txt`).
3. **Another ORA-06550: can this user ask at all?** The same question with the text `BEGIN NULL; END;`. It fails too where the user may not call DBMS_SQL, which the question uses: `Unknown`. It is asked once for each connection (`InText::can_ask`; Java keeps the answer in `Database.canAsk`).
4. **Does the `CALL` compile?** The same question with a variable for each bind. It does not: `NotCompiled`. It compiles: after PLS-00363 `Gives`, as only the bind was another, else `Unknown`. PLS-00204 there is `Unknown` too.
5. **A `CALL` which succeeds after `NotCompiled`** is refused, with a descriptor and in Java, and the message says that it ran. A value may have been lost, and the question was wrong.

With a database, a parameter which is `Unknown` because of PLS-00204 is refused before the `CALL` runs, with `CASE` as the remedy: the descriptor and Java messages say to write the function in PL/SQL, as `CASE` for `DECODE` (and the descriptor message to name the host variables in `USING`); Java's refusal for a CHARF says the same and to write the block, which takes `CASE`. `raw_reads` takes `In` as "only read" and the others as not, and asks no more than step 2; with a database, where step 2 of a `CALL` has PLS-00204, it refuses before the `CALL` runs: the question does not tell whether a NULL text or a short VARRAW is only read, and `CASE` is again the remedy. With the interpreter `Database::parameters_of_call` answers instead of 2 to 4: it compiles the block which `call_block` writes. A `CALL` has no SQL of its own, so no answer of the description is asked for; an error there is `NotCompiled`. So with the interpreter a `CALL` whose text has PLS-00204 is `NotCompiled`, runs, and gives its ORA-06550 PLS-00204 (SQLCODE -6550): the refusal with `CASE` is that of a database.

### CALL in Java with a database

Static and prepared, as both go through `CobolDatabase.execute` or `executeBlock`. JDBC gives NULL for a parameter IN, so that a value which stays cannot be told from NULL (`calledBack`), and it has no CHAR bind of a size in bytes for what comes back.

1. Before the `CALL`, `modeOf` is asked for each bind which has a value or is a CHARF. First one question with an expression for all of them, which is enough where all are IN; else one for each.
2. `In`: the bind is not registered as an OUT parameter, and its host variable keeps its value. This holds for a CHARF too.
3. `Gives`: NULL which comes back is NULL. A CHARF is refused (`refuseCharfGiven`): not yet.
4. `Unknown` (also where the text has a function which only SQL has): a bind with a value and a CHARF are refused. `NotCompiled`: the `CALL` runs and has its SQLCODE.
5. These refusals come before the `CALL` runs. The only one after it is that of a `CALL` which succeeds after `NotCompiled`; it takes the place of the refusal of `calledBack`.

At a connection which keeps bytes (`rawRoute`) a text in a `CALL` is refused before it runs, as before. A block asks as before: `rawReads` for a NULL before it, `readsEmpty` for an empty text after it, so no bind is asked twice; both call `modeOf`.

## Only read

A host variable which a block only reads, or gives only to parameters IN, gets nothing: no blanks ("If a NULL is returned", 4-8), no change of its indicator, no ORA-01405. With a database this is so for blocks and `CALL`, run and compiled, and for blocks and `CALL` in Java. For an empty text it is measured (`an_empty_text_which_a_block_only_reads_t0662`): the client leaves the bind as it was sent. For a NULL no page says it; it is our reading, as the blanks are of SQLLIB. The interpreter gets the same rule.

- **What the interpreter gives back.** At the end of `executed` a bind whose `BindUse` does not give (`!u.gives`) keeps what was sent, as a host table does already. So an empty text comes back empty and not as NULL.
- **What it tells.** `Session::read_binds`: for each bind of the last block whether it is only read, `!u.gives`. `executed` sets it when its own block has ended, with an error or not, so that a block of EXECUTE IMMEDIATE within it does not answer for it; it is empty before. For `CALL` its places, and those of `undefined_binds`, go through `bind_order`.
- **Who asks.** `raw_reads` and `table_reads` ask the database before the block, as before; for the interpreter they give `false` where the text does not tell. The answer after the block is joined there: `executed_call`, `executed_block` and the loop for each element take `reads` and set those which `Database::read_binds` names. A database tells none. `sets` and `table_sets` see one list.
- **No second compilation of a block.** The compilation asks for the columns of the SQL of the block, and an answer of the description is taken once. A question before the block would take the answer which the block needs.
- **By the text, not by what ran**: `IF FALSE THEN P_IO(:V:I)` returns `V`, with the interpreter as with a database.
- **After the block** `raw_kept` leaves out an item which came back as it was sent. `give_back` and `null_into` ask nothing.
- `asks_parameter` and `asks_bound` stay: with a database an empty text needs no question.

## Decisions

| Decision | Reason |
| --- | --- |
| The interpreter tells the parameters of a block after it, and those of a `CALL` before it | The descriptor of a `CALL` has to be refused before it runs, and compiling a `CALL` asks for no answer; compiling a block does |
| PLS-00363 is no answer without the question with variables | It can be of a literal at a parameter OUT; then the `CALL` fails by itself, and its SQLCODE goes to the program |
| With a database, PLS-00204 is `Unknown`, refused before the `CALL` runs, with `CASE` as the remedy | The `CALL` of SQL takes the function which only SQL has, and runs; the question, a block of PL/SQL, cannot compile it and tells no parameter. Parsing the `CALL` itself does not tell the modes either (`design/probes/procobol-calls/call-parse.txt`). A value may be lost if the `CALL` runs without the parameter known; writing `CASE` for `DECODE` lets the question compile and tell it. With the interpreter the `CALL` is `NotCompiled`, runs and gives ORA-06550 PLS-00204 (SQLCODE -6550) |
| Three questions before a `CALL` is taken for one which does not compile | The first one fails also where the user may not call DBMS_SQL, and then the `CALL` succeeds |
| A `CALL` which does not compile is run | Its SQLCODE is what the program gets today, and tests |
| The answer of the database is not kept for the next execution | The program can create the procedure anew with another mode. In Java a `CALL` with a value costs one question for each execution |
| A CHARF for OUT in Java is not yet | A `CALL` in EXECUTE IMMEDIATE of a block, with a CHAR variable, would have it, but its errors get lines of the block, which are not measured. The block of the remedy runs |
| An empty text which is only read is SQLCODE 0 | Measured with a database |
| Its indicator stays | Measured with a database |
| A host table which one place writes counts as written | One question for each table; the guide tells it |

## Refusals

| What | Words | Where |
| --- | --- | --- |
| A prepared `CALL` with a descriptor which gives a value | `not supported with a database yet: a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING` | `to_database.rs`, before it runs |
| With a database, a `CALL` whose text has a function which only SQL has, as `DECODE`, with a descriptor | `not supported with a database yet: a CALL with a descriptor or an SQLDA whose text has a function which only SQL has, as DECODE, so that the database does not tell its parameters: write the function in PL/SQL, as CASE for DECODE, and name the host variables in USING` | `to_database.rs` and `CobolSql.java`, before it runs |
| With a database, the same, with a NULL text or a short VARRAW in `USING`, static or prepared | `not supported with a database yet: whether the CALL only reads a host variable, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | those, before it runs |
| Java: a value for a parameter of such a `CALL` | `not supported in Java: whether CALL gives the bind variable 1 a value, which the database does not tell, as its text has a function which only SQL has, as DECODE: write the function in PL/SQL, as CASE for DECODE` | `CobolDatabase.java`, before it runs |
| Java: a CHARF for a parameter of such a `CALL` | the CHARF message of Java, and `write the function in PL/SQL, as CASE for DECODE, and write the block BEGIN ...; END; in its place` | the same |
| A prepared `CALL` with a host table | the words of today, and `; for a CALL write the block BEGIN ...; END; in its place` | the same |
| Java: a CHARF for a parameter which is OUT, or not known | the words of today, and `; write the block BEGIN ...; END; in its place` | `refuseCharfGiven`, before it runs |
| Java: a value for a parameter whose mode is not known | `not supported in Java: whether CALL gives the bind variable 1 a value, which the database does not tell, as where the user may not call DBMS_SQL: write the block BEGIN ...; END; in its place` | before it runs |
| A `CALL` which succeeds although its question says that it does not compile, with a descriptor or, in Java, with a bind which was asked | `not supported: what the CALL gave its parameters, as the database compiled it when it ran, but not when it was asked: ` and the remedy of the row it belongs to, `; the CALL was executed: what it committed stays in the database, and its other changes are rolled back, as the program ends here without COMMIT` | after it |
| An answer which is not there | the words of today, `the description of the input has no answer for` | `answered` |

## Who is affected

For the guide, in three languages, with an example which a test runs. The rows of a `CALL` go into databases.md, the last five into the table of sqlca.md. sql.md says beside `CALL` with host variables: a prepared `CALL` with a host table and without an answer of its own gets what `other-sql` says, and the table stays as it was.

| A program which | Old | New | What to do |
| --- | --- | --- | --- |
| with a database, executes a prepared `CALL` whose procedure gives a value | the item kept its value, SQLCODE 0 | the item has the value; NULL without an indicator is -1405 | Give an indicator where it can be NULL |
| does so, or `EXECUTE IMMEDIATE 'CALL ...'`, with `plsql = "interpreter"` and no `connect` | an answer of the description or `other-sql` stood for it; the procedure did not run | the procedure runs, and its errors come; one which the program did not create is -6576 | Create the procedure in the program, or take `plsql = "mock"` for the answers |
| executes a prepared `CALL` with host variables or a descriptor in USING, not with a host table, and has only `other-sql`; also where all parameters are IN | SQLCODE of `other-sql` | the run stops: no answer | Add an answer: `statement = "CALL P(:A)"`, `sqlcode = 0`, and `sets` for what comes back into host variables |
| does so, and the procedure gives a VARYING, or a VARCHAR of VAR, more characters than its length field had | the value was lost | the run stops, `USQ096` | Move the declared length to the length field before it |
| does so with one item for two parameters OUT which give different values | the values were lost | the run stops, `USQ125` | An item for each |
| executes one with a descriptor, by `EXECUTE` or `OPEN`, with a database or the interpreter, and the procedure gives a value | nothing came back | refused | Name the host variables in USING |
| does so with a host table and the interpreter without `connect` | the procedure did not run | refused | `BEGIN P(:A); END;` |
| with a database, executes a `CALL` whose text has a function which only SQL has, as `DECODE`, with a descriptor (also where all parameters are IN), and in Java with a value or a CHARF | it ran | it stops before the `CALL` | Write the function in PL/SQL, as `CASE` for `DECODE`, and name the host variables in `USING`; in Java write `CASE`, and the block for a CHARF |
| with a database, gives a NULL text or a short `VARRAW` to a parameter of a `CALL` whose text has a function which only SQL has, as `DECODE` | the item got blanks, or the run stopped with `USQ078` in a static `CALL`; a prepared one gave nothing back | it stops before the `CALL` | Write the function in PL/SQL, as `CASE` for `DECODE` |
| is translated to Java, and gives a value to a parameter IN of a `CALL`, or gets NULL from one OUT into an item with a value, static or prepared | the run stopped after the `CALL` had run | it goes on | Translate again |
| is translated to Java, and has a value in the item of a parameter of a `CALL` whose mode the database does not tell, as where the user may not call DBMS_SQL; the parameter is OUT and comes back with a value | it ran | it stops before the `CALL` | Write `BEGIN P(:A); END;`, or give the user the right to call DBMS_SQL |
| executes a prepared `CALL` with a descriptor, with a user who may not call DBMS_SQL, by `run`, compiled or in Java | it ran, and what came back was lost | it stops before the `CALL`, also where all parameters are IN | Name the host variables in USING, or give the right |
| gives a NULL VARCHAR2 to a parameter IN, with the interpreter | blanks | the item keeps its text | None; test the indicator |
| gives blanks with PICX=VARCHAR2, or a VARYING or a VAR STRING, CHARZ, VARCHAR or LONG VARCHAR of no characters, without an indicator to a parameter IN, with the interpreter | SQLCODE -1405 after the block had run | 0, as with a database | None; a test for -1405 there finds nothing |
| does so with an indicator of 0 | the indicator was -1 | it stays 0, as with a database | Test the item, not the indicator |
| gives a VARRAW whose length field is less than its data to a parameter IN, with the interpreter | the run stopped, `USQ078`, where the rest of the data was used | the data stay | None |
| gives one item of USING for a parameter IN and one OUT of a prepared block, with the interpreter | the run stopped, `USQ125` | the value of the one OUT | None |

## Known limits

- What a block or `CALL` gives into a descriptor (9-23) is not done yet.
- Java: a `CALL` which gives a PIC X with PICX=CHARF a value.
- `EXECUTE IMMEDIATE` of a `CALL` in a block, of a unit which the program created, is not in the interpreter yet.
