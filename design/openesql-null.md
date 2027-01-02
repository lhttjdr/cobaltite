# A NULL without an indicator in OpenESQL

## Purpose and limits

What a program of OpenESQL gets when the database gives a NULL for a host variable which has no indicator variable, and where the run ends: with `run`, compiled and in Java, with the answers of a description, and through ODBC with `run`.

- Cases: [cases/openesql-null.tsv](cases/openesql-null.tsv). `OES-024` and `OES-049` of [opentp1-openesql.md](opentp1-openesql.md) hold the codes of the `FETCH`.
- Users read [openesql.md](../docs/using/input/openesql.md), "Errors of cursors, NULL and EXECUTE IMMEDIATE".
- [Where the runtime reads an item by itself](#where-the-runtime-reads-an-item-by-itself) holds for each item which is not known, also for Pro\*COBOL with UNSAFE_NULL=YES.
- Not here: the rest of a VARRAW (`USQ078`), what Pro\*COBOL gives for a NULL ([procobol-host-variables.md](procobol-host-variables.md)), Db2.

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

A compiled program has the looks in all programs of its run, also in those without SQL: one of them can get the item as a parameter. The condition is of the whole run (`can_arise`), so a program whose `FETCH` has an indicator on each item has the looks too where another statement or program of the run makes it true (`ONI-067`).

## Where the runtime reads an item by itself

Most uses are in the list of the checks of an operation ([checks-of-operations.md](checks-of-operations.md)) and end the run before the statement. These places read an item later than at its statement, or not by the list. Each has to look by itself:

| What the runtime reads | `run` | Compiled | Cases |
| --- | --- | --- | --- |
| The exit status at the end of the first program: the item of `GOBACK RETURNING` or `GIVING`, or RETURN-CODE | one look behind the `match` of both arms (`run_at` of `interp/src/lib.rs`, `check_known` of `area`), with the position of the end | an item of `GOBACK RETURNING` or `GIVING` before the end of the block; RETURN-CODE at `End::Leave` in every dialect (row below) and in `cbl_stop` | `ONI-038`, `ONI-042`, `ONI-045`, `ONI-064`, `ONI-065` |
| The item of `STOP RUN GIVING` | before the end of the block (`check_known_at_end`) | the same | `ONI-039` |
| What a called program gives back: the item of `RETURNING` in its header | `given_back` | before the end of the block | `ONI-041`, `ONI-061` |
| The same: RETURN-CODE, without an item and without `RETURNING` in the header, in every dialect | `check_known` of RETURN-CODE in `given_back`: for Micro Focus before the area is made; without a system area it is the item `from` | `check_known` of RETURN-CODE at `End::Leave` without an item, in the path where the program leaves: where it fills `@sa` (Micro Focus), and before the program returns in every dialect without a system area (IBM as-described, GnuCOBOL integers, RM giving-by-reference, Hitachi as-described), not behind `has_area`; a program with `RETURNING` in the header gives back that item and does not look at RETURN-CODE (`ONI-068`); a first program whose `EXIT PROGRAM` goes on does not look | `ONI-042`, `ONI-044`, `ONI-064`, `ONI-065`, `ONI-066`, `ONI-068` |
| RETURN-CODE of the calling program, which gets that of the called one | `defines` in both arms without RETURNING, in place of `undefined.defines`: it is known then | by `cbl_move_to`; for the dialects whose RETURN-CODE is copied: `knows` behind the copy, which is right as the called program looked at its RETURN-CODE at `End::Leave` first (row above) | `ONI-043`, `ONI-044` |
| LINE, COLUMN, AT, SIZE, colours and TIME-OUT of the screen, counts in JSON and XML | `number` of `screens.rs`, `markup.rs` | `check_known` of `expression_uses` before `Entry::Number` is evaluated, and of the uses of an `Entry::Place` but the place itself, in `cics_locator` (`llvm/src/emit/cics.rs`), for the screen as for EXEC CICS and EXEC DLI; the item of a place where it is used | `ONI-052` |
| The subscripts of an item on the screen | `known_range_at` | the same for the uses of an `Entry::Place` but the place itself, where the function has no numbers of occurrences | `ONI-053` |
| Keys, record lengths, LINAGE and its next page, ASSIGN | the list, `page_places` | the same | `ONI-046`, `ONI-047` |
| The name of CALL and CANCEL, the arguments of a program which only an answer gives | the list; where it is called | the same | `ONI-048`, `ONI-060` |
| Host variables sent to the database, names of connections, FOR, ABSOLUTE | where the statement reads them (`sql.rs`) | the same | `ONI-049` |
| The text of PREPARE and EXECUTE IMMEDIATE | goes on, and what the statement did is not known | ends there | `ONI-050` |
| Keys of SORT, controls and sums of the report writer | operations of their own, by the list; a record which is not known ends at RELEASE | the same | `ONI-054`, `ONI-055`, `ONI-058`, `ONI-062` |

Special registers and FILE STATUS are receivers: a MOVE of the item to one ends the run, and what the runtime puts there is known.

Not tried: messages of a CD (`SEND`, `RECEIVE`), INVOKE, and EXEC CICS and EXEC DLI in a program with OpenESQL. By reading, they look at their names, numbers and areas (`known_range_at`, `end_places`), and compiled programs check the subscripts and numbers of each option in `cics_locator`.

## Decisions

- **The item is marked, not kept and not refused.** The page has the program go on, and tells nothing of the value. A program which tests SQLSTATE and leaves the item alone is right by every reading, so it runs.
- **Both parts are needed for a compiled program.** Without the call of `host_not_known` it ends at the `FETCH`; without the condition of `can_arise` one which does not look at a field of the SQLCA does.
- **One method names the statements.** A statement whose NULL is settled later, as `SELECT INTO` or `CALL`, is added in `goes_on_after_null`; then compiled programs look for it without another change. `can_arise` goes by `into`: for a statement which gets its values in `uses`, as `CALL`, its parameters which come back have to be asked there too. The reason of the mark (`why` in `put_row`) and the words of `null_fetched` name `FETCH` and its page: with another statement they have to go by the statement.
- **The exit status is a use.** The old value of the item would tell the system a result which the program did not get. A NULL which goes there ends the run with status 3 and its message, for Pro\*COBOL too, where the value is "undefined" (Programmer's Guide 10.2, 5-4).
- **The exit status read from RETURN-CODE is looked at in every dialect, run and compiled alike.** At `GOBACK`, at the end of the program's text, and at `EXIT PROGRAM` of a called program, without `RETURNING` in the header and without an item, the exit status is RETURN-CODE. `run` looks at it in `given_back` and at the end of the run. Micro Focus compiled programs looked at it where `@sa` is filled from it; in the dialects without a system area (IBM as-described, GnuCOBOL integers, RM giving-by-reference, Hitachi as-described) nothing looked at it in a compiled program, so a called program whose RETURN-CODE was not known returned, the CALL copied the old bytes into the caller's RETURN-CODE and cleared the mark, and the run went on without a word. Now `End::Leave` looks at RETURN-CODE in the path where the program leaves, before it returns, in every dialect: a value not known ends the run with status 3 and the message of `run`, for the first program and for a called one (`ONI-064`, `ONI-065`). An `EXIT PROGRAM` of a first program goes on and does not look (`ONI-066`); a value put into RETURN-CODE before the end, and a CALL without RETURNING which gets the known code of the called program, still end well (`ONI-042` to `ONI-044`, `ONI-066`). `STOP RUN` without GIVING looked at RETURN-CODE in `cbl_stop` already, in every dialect (`ONI-064`, `ONI-065`).
- **RETURN-CODE after a CALL is that of the called program** (HRLHLHPDF804), also where the CALL passed RETURN-CODE and it got a NULL there. Only a CALL with RETURNING leaves the NULL in it.
- **The look is of the whole run.** `can_arise` is true if any program of the run has a source of bytes not known: a `FETCH` of OpenESQL with a host variable without an indicator or with a descriptor; `UNSAFE_NULL=YES`; a look at a field of the SQLCA other than `SQLCODE` (as `SQLSTATE` or `SQLWARN2`) or at all of it; a block of PL/SQL whose host variables can be one; a statement of Pro\*COBOL with a `FOR` of 0 or less or a host variable (which can be 0 at run time), in a program with an SQLCA; `CBL_ALLOC_MEM` of Micro Focus; a failed `MQCONN`. Then the code looks in every program of the run, also in one whose `FETCH` has an indicator on each item (`ONI-067`). A run with none of these has no look, and neither has one whose `FETCH`es have an indicator on each item with only `SQLCODE` or nothing of the SQLCA looked at, without `UNSAFE_NULL=YES`, and for Db2 (`ONI-033`). Where the code looks it asks one flag before each use, 0 to 3 % of the time while no NULL has come (release build; loops of arithmetic, of characters, and 100,000 rows, without a screen; measured on a run with a `FETCH` without an indicator). What it costs after one has come is not measured.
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
- Java ends earlier than the use, not yet otherwise, as a host variable is marked as a whole there (also `ONI-042` to `ONI-044`, `ONI-057`, `ONI-061`, `ONI-062`): at a MOVE or STRING of the item (`ONI-006`), at a CALL which passes it to a program that uses it (`ONI-035`), when a program that got the NULL into its parameter comes back (`ONI-010`), and where a known part of the item or of its storage is used (`ONI-036`, `ONI-037`).
- Java does not look at the item of `GOBACK GIVING` in the first program yet, where the description of the input (`rest = "unknown"`) leaves it not known: the run ends with the number of its bytes (`ONI-063`). At `STOP RUN GIVING`, and for a NULL, it looks (`ONI-038`, `ONI-039`). Compiled programs do not take `rest = "unknown"` at all: they refuse such a description before the program starts, ``not supported in compiled programs: `rest = "unknown"` for the parameter P``, with status 3 (`ONI-063`; `described.rs`, `fill_parameters`).
- Java does not translate `GEN-SQLCA` yet.
- `GET DIAGNOSTICS` through ODBC after such a `FETCH` is the point `USQ092`: the driver has no record for the NULL.
