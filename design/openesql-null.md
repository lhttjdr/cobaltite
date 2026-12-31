# A NULL without an indicator in OpenESQL

## Purpose and limits

What a program of OpenESQL gets when the database gives a NULL for a host variable which has no indicator variable, and where the run ends: with `run`, compiled and in Java, with the answers of a description, and through ODBC with `run`.

- Cases: [cases/openesql-null.tsv](cases/openesql-null.tsv). `OES-024` and `OES-049` of [opentp1-openesql.md](opentp1-openesql.md) hold the codes of the `FETCH`.
- Users read [openesql.md](../docs/using/input/openesql.md), "Errors of cursors, NULL and EXECUTE IMMEDIATE".
- Not here: the rest of a VARRAW (`USQ078`), Pro\*COBOL ([procobol-host-variables.md](procobol-host-variables.md)), Db2.

## What the pages say

| Question | Answer | Page |
| --- | --- | --- |
| SQLCODE, SQLSTATE and flags of the `FETCH` | 0, or -19425 with `ANSI92ENTRY`; 22002 and `SQLWARN2` in both cases | wyi1742952484157 and pih1742952490398 (12.0), heq1743705265507 and ioo1743705272041 (9.0) |
| The other columns | With the error "no further columns are processed"; without it they are | wyi1742952484157 |
| What the host variable has | On no page | searched: [evidence](../docs/evidence/sql.md) |
| The text of -19425 | "NULL value returned but no indicator variable supplied", in the column Message of the SQLCODE table | `dbdata.htm` of Server Express 2.0 and 4.0 SP2. The table of 12.0, hqm1742952528237, has no line for -19425 |
| `SQLERRD(3)` after -19425 | On no page | |

## Parts

| Where | What | Used by |
| --- | --- | --- |
| `crates/cobaltite-runtime/src/sql.rs`: `Sql::goes_on_after_null` | The one answer to "does this statement of OpenESQL go on after a NULL without an indicator, with the item not known": a `FETCH`, and nothing else | the two below |
| `crates/cobaltite-description/src/sql.rs`: `put_row`, the arm of a NULL for OpenESQL | Marks the item by `host_not_known` and notes that a NULL came | run, compiled |
| `crates/cobaltite-ir/src/unknown.rs`: `can_arise` | Whether the code of a compiled run looks for marks | compiled |
| `crates/cobaltite-description/src/sql/open_esql_errors.rs`: `null_fetched` | The codes, the flag and the text | run, compiled |
| `crates/cobaltite-java/src/CobolSql.java`: `putRow`, `nullFetched` | The same in Java, whose code always looks. Only the text of -19425 is new there | Java |

`check`, `lint` and the graph say nothing of it: that a NULL comes is a value of the run. `can_arise` is also asked by `CBL_ALLOC_MEM` of `run` (`cobaltite-interp/src/library.rs`), where it is true already.

## Steps

1. **Lowering for a compiled run.** `can_arise` is true if any program of the run has a statement for which `goes_on_after_null` holds and which has an item of INTO without an indicator, or a descriptor, whose indicators are known only in the run. This condition stands by itself, as that of UNSAFE_NULL does, and not behind `has_area`: a program which looks at SQLCODE alone, or at nothing, can use the item too.
2. **The row is put**, column by column. For a NULL without an indicator:
   1. `host_not_known` marks the item: the whole item, and with level 49 the length and the text. The bytes stay as they were.
   2. With `ANSI92ENTRY`, and no SQLCODE in an answer of the `FETCH` itself, no further column and row is put. Else the next column is put.
3. **The codes** come from `null_fetched`: 0 or -19425, 22002, `SQLWARN2`, and with -19425 the text in `SQLERRMC`, its 54 bytes in `SQLERRML`, and in `MFSQLMESSAGETEXT`. `ERRORMAP` is applied after that and can look for the text.
4. **The program goes on.** The mark moves with the characters and ends the run at the first use, by the rules of [unknown-contents.md](unknown-contents.md), in each program of the run. With `run` and compiled; Java ends earlier in some programs (Known limits). A value put into the item ends the mark, also that of a later column of the same row, or of a later `FETCH`.

A compiled program has the looks in all programs of its run, also in those without SQL: one of them can get the item as a parameter.

## Decisions

- **The item is marked, not kept and not refused.** The page has the program go on, and tells nothing of the value. A program which tests SQLSTATE and leaves the item alone is right by every reading, so it runs.
- **Both parts are needed for a compiled program.** Without the call of `host_not_known` it ends at the `FETCH`; without the condition of `can_arise` one which does not look at a field of the SQLCA does.
- **One method names the statements.** A statement whose NULL is settled later, as `SELECT INTO` or `CALL`, is added in `goes_on_after_null`; then compiled programs look for it without another change. `can_arise` goes by `into`: for a statement which gets its values in `uses`, as `CALL`, its parameters which come back have to be asked there too.
- **Programs which cannot get such a NULL pay nothing.** With an indicator on each item, without a `FETCH`, and for Pro\*COBOL and Db2 the code has no look (`ONI-033`). One which can asks one flag before each use, 0 to 3 % of the time while no NULL has come (release build; loops of arithmetic, of characters, and 100,000 rows). What it costs after one has come is not measured.
- **The text is that of Server Express.** Its table has it as the message of the code, as the table of 12.0 has "Cursor is duplicated" for -19516. An older source counts where the newer ones are silent. It is not measured.
- **`SQLERRD(3)` after -19425 stays not known**: no page gives it, and rows before the NULL may have been put.

## Refusals

| What | Where | Words |
| --- | --- | --- |
| A use of the item | at the use | `D is used, but what is in it is not known, as it comes from a NULL without an indicator, after which the page of FETCH of OpenESQL does not tell what the host variable has (wyi1742952484157)` |
| `SQLERRD(3)` after -19425 | at the use | `SQLERRD(3) after SQLCODE -19425, a NULL without an indicator, for which no page of OpenESQL gives it (wyi1742952484157, hqm1742952528237 of Visual COBOL 12.0): <statement>` |
| `SELECT INTO`, and a parameter of `CALL`, which get such a NULL | at the statement | as before: `the description of the input has NULL for :D, which has no indicator`; for `CALL`, `which is for Pro*COBOL` |
| Such a `FETCH` with another SQLCODE of the database | at the statement | the point `USQ084` |

`run` and compiled programs name the item which is used, that of a table without its subscript: `W is used`. Java names the host variable as the `FETCH` has it: the item over level 49, the group, or `SQLVAR(1)`. The way out is an indicator, or a test of SQLSTATE before the use.

What the program displayed and wrote before the use stays; changes of a database which it did not commit are rolled back, as with any error in the run.

## Known limits

- `SELECT INTO` and `CALL` with such a NULL are refused, not yet done: their pages do not tell of it.
- Compiled programs and Java have no ODBC yet.
- Java ends earlier than the use, not yet otherwise, as a host variable is marked as a whole there: at a MOVE or STRING of the item (`ONI-006`), at a CALL which passes it to a program that uses it (`ONI-035`), when a program that got the NULL into its parameter comes back (`ONI-010`), and where a known part of the item or of its storage is used (`ONI-036`, `ONI-037`).
- Java does not translate `GEN-SQLCA` yet.
- `GET DIAGNOSTICS` through ODBC after such a `FETCH` is the point `USQ092`: the driver has no record for the NULL.
