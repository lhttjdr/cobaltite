# Prepared CALL, and host variables which a block only reads

## Purpose and limits

Two questions of Pro\*COBOL: what a `CALL` of dynamic SQL gives back, and which host variables of a block or `CALL` count as returned, so that a NULL fills a VARCHAR2 with blanks or is ORA-01405. For blocks and `CALL`, static and prepared, run by a database, by the interpreter of PL/SQL and by the answers of a description. Not here: host tables of a prepared `CALL`, what comes back into a descriptor, and the other precompilers.

- Cases: [cases/procobol-calls-and-nulls.tsv](cases/procobol-calls-and-nulls.tsv).
- Users read [databases.md](../docs/using/input/databases.md), [sql.md](../docs/using/input/sql.md) and [sqlca.md](../docs/using/input/sqlca.md#texts-and-null-in-host-variables).
- What a returned value does to its item: [procobol-host-variables.md](procobol-host-variables.md).

## Parts

| Where | What |
| --- | --- |
| `crates/cobaltite-description/src/sql.rs` | `gives_back(text)`, new: a block (`is_plsql_block`) or a text whose first word is `CALL`. `to_the_database`: who executes a statement. The arms of `answered` with `dynamic_block`: the `sets` of an answer and of a database |
| `crates/cobaltite-description/src/sql/database.rs` | `bound_dynamic`: the place-holders of a prepared text. `Database::reads_only`, new |
| `crates/cobaltite-description/src/sql/to_database.rs` | `ExecuteImmediate`, `ExecutePrepared`: the binds and what comes back. `raw_reads`, `table_reads`: the one question "is it only read". `raw_kept`: such a one gets nothing |
| `crates/cobaltite-description/src/sql/interpreted.rs`, `crates/cobaltite-plsql/src/run.rs` | The interpreter: `reads_only`, from `bind_use` |
| `crates/cobaltite-java/src/CobolSql.java`, `CobolDatabase.java` | The same rules, without the interpreter, which Java refuses. `CobolDatabase.isPlsql` is `gives_back` |

`run` and compiled programs share the code. `check`, `lint` and the graph take each host variable of USING as "set or used" and ask none of this.

## A prepared CALL

A `CALL` in the text of dynamic SQL is the `CALL` of EXEC SQL: "the concepts presented earlier for the embedded PL/SQL block hold true for the CALL statement" (Pro\*COBOL Programmer's Guide 10.2, 6-16), and what a prepared block gives goes to the host variables of USING (9-22).

1. **Who executes it.** `to_the_database` for `ExecutePrepared` and `ExecuteImmediate`: with `plsql = "interpreter"` also a `CALL`, as `parses_at_prepare` has it. With `plsql = "mock"` and `connect` it stays with the database. An `OPEN` of such a statement is an `ExecutePrepared` already (`executed_by_open`).
2. **Its place-holders.** `bound_dynamic` leaves `INTO :B` of a `CALL` in the text (`into_stays`), so that it is a place-holder, as `binds` counts it for DESCRIBE. `INTO` of a query is still left out.
3. **Before it runs**, for `gives_back(t)` where the code asks `is_plsql_block(t)`: `refuse_two_places`, the names of USING (`of_using`) and `raw_reads`.
4. **A descriptor.** A block with one is refused as before. For a `CALL` each bind which its text may give a value (`Gives::Perhaps`, `Surely`) is asked, with the question of `raw_reads`, whether the `CALL` only reads it. All only read: it runs. Else it is refused, and nothing runs.
5. **After it**: `sets`, as for a block, and no longer `compiled`. A number is cut and not rounded (`rounded_by_block` leaves out `CALL`).
6. **Answers.** `sets` is allowed for it. With USING or a descriptor it needs an answer of its own; without place-holders `other-sql` may answer.

The places which ask `is_plsql_block` and stay: the semicolon at the end and binds by name (`bound_text`), host tables (6-13 is of blocks), SQLERRD(3) (`oracle_count`, 1 for a block, USQ119 for `CALL`).

## Only read

A host variable which a block only reads, or gives only to parameters IN, gets nothing: no blanks ("If a NULL is returned", 4-8), no change of its indicator, no ORA-01405. No page says it of a parameter IN; it is our reading, and Oracle Database Free cannot prove it, as the blanks and ORA-01405 are of SQLLIB. The modes of the parameters are of the database.

- **The question** is asked before the block runs, by `raw_reads` and `table_reads` only, where the text does not tell (`Gives::Perhaps`) and the answer counts (`asks_parameter`, `asks_bound`).
- **When it counts**: a short RAW; a text (`BindKind::Text`) which is NULL for PL/SQL: sent as NULL, or empty (`value` is `None` or has no bytes). An empty text is a PIC X of blanks with PICX=VARCHAR2 and a VARYING of length 0. So too for an element of a host table of VARCHAR2.
- **Who answers**: first `Database::reads_only(text, binds)`. `None`, the default, means that it cannot tell; then the database compiles the question as before (`compiled_only`, `not_reached`).
- **The interpreter** answers `reads_only` with the modes of its compilation. `Options::only_uses` ends `executed` where `uses` is known: before a host table is emptied and before anything runs. The answer is `!uses[k].gives` for each bind. For `CALL` the binds of the block which `call_block` writes go back by `bind_order`. The sizes of binds are left at their default for the question. An error or a refusal is `None` for all: the block itself tells it then.
- **By the text, not by what ran**: `IF FALSE THEN P_IO(:V:I)` returns `V`, with the interpreter as with a database.
- **After the block** `raw_kept` leaves out an item which came back as it was sent. `give_back` and `null_into` ask nothing.

## Decisions

| Decision | Reason |
| --- | --- |
| The interpreter is asked before the block, by a compilation of its own | The descriptor of a `CALL` has to be refused before it runs; and both ways ask at one place. Ruled out: a list after the block, which an inner block of EXECUTE IMMEDIATE would overwrite |
| The answer of the database is not kept for the next execution | The program can create the procedure anew with another mode. An empty text for a parameter costs one question for each execution |
| An empty text which is only read is SQLCODE 0 | 14-30 is of a NULL which comes back; `IF :V IS NULL` is 0 too |
| Its indicator stays | As where the block only reads it. 6-2, "when exiting the block, if a host variable is NULL", does not say whether it means one which got no value |
| A host table which one place writes counts as written | One question for each table; the guide tells it |
| A cursor variable of a strong type beside such an item: not told, counts as returned | It does not compile as SYS_REFCURSOR |

## Refusals

| What | Words | Where |
| --- | --- | --- |
| A prepared `CALL` with a descriptor which gives a value | `not supported with a database yet: a CALL with a descriptor or an SQLDA which gives the place-holder :A a value, or may give it one: name the host variables in USING` | `to_database.rs`, before it runs |
| A prepared `CALL` with a host table | the words of today, and `; for a CALL write the block BEGIN ...; END; in its place` | the same |
| An answer which is not there | the words of today, `the description of the input has no answer for` | `answered` |

## Who is affected

For the guide, in three languages, with an example which a test runs. The first five rows go into databases.md, the last three into the table of sqlca.md.

| A program which | Old | New | What to do |
| --- | --- | --- | --- |
| executes a prepared `CALL` whose procedure gives a value | the item kept its value, SQLCODE 0 | the item has the value; NULL without an indicator is -1405 | Give an indicator where it can be NULL |
| does so, or `EXECUTE IMMEDIATE 'CALL ...'`, with `plsql = "interpreter"` and no `connect` | an answer of the description or `other-sql` stood for it; the procedure did not run | the procedure runs, and its errors come; one which the program did not create is -6576 | Create the procedure in the program, or take `plsql = "mock"` for the answers |
| does so with USING and with answers, and has only `other-sql` | SQLCODE of `other-sql` | the run stops: no answer | Add an answer: `statement = "CALL P(:A)"`, `sqlcode = 0`, and `sets` for what comes back |
| does so with a descriptor, and the procedure gives a value | nothing came back | refused | Name the host variables in USING |
| does so with a host table and the interpreter without `connect` | the procedure did not run | refused | `BEGIN P(:A); END;` |
| gives a NULL VARCHAR2 to a parameter IN, with the interpreter | blanks | the item keeps its text | None; test the indicator |
| gives blanks with PICX=VARCHAR2, or a VARYING of length 0, without an indicator to a parameter IN | SQLCODE -1405 after the block had run | 0 | None; a test for -1405 there finds nothing |
| does so with an indicator of 0 | the indicator was -1 | it stays 0 | Test the item, not the indicator |

## Known limits

- What a block or `CALL` gives into a descriptor (9-23) is not done yet.
- `EXECUTE IMMEDIATE` of a `CALL` in a block, of a unit which the program created, is not in the interpreter yet.
