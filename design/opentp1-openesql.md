# Sequences of OpenESQL and of TX

## Purpose and limits

What a program of OpenESQL sees over several statements: cursors, connections, transactions, options and the SQLCA. And what the calls of TX of OpenTP1 do where a transaction has more than one branch, or in an MHP. Other calls of OpenTP1 are in [the design of OpenTP1](opentp1.md) and its table.

- Cases: [cases/opentp1-openesql.tsv](cases/opentp1-openesql.tsv), `OES-` for OpenESQL and `OTS-` for TX.
- Users read [the guide of OpenESQL](../docs/using/input/openesql.md) and [that of OpenTP1](../docs/using/input/README.md#opentp1).
- The expected results are those of the pages of Enterprise Developer 12.0 and of OpenTP1 Version 7 (3000-3-D55-A0, 3000-3-D51-A0). A row of state `defect` has what the page says, not what the run does.
- The forms of the statements are on [the list of open forms](open-forms/openesql.txt); the rows here do not answer them.

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/sql.rs` | `Session` (`open`, `prepared`, `connection`, `autocommit`), `closes_cursors`, `autocommits`, `connection_change`; the path with the answers of a description, for run and compiled programs |
| `crates/cobaltite-description/src/sql/connections.rs` | `Connections`: which connections are left; the cursors which end with one, and what a statement gets without one; only with answers. `connection_at`, the connection of a statement, is for both |
| `crates/cobaltite-description/src/sql/open_esql_errors.rs` | What a `FETCH` of a cursor which is not open gives, a NULL without an indicator, and the rows of `EXECUTE IMMEDIATE` |
| `crates/cobaltite-description/src/sql/to_odbc.rs`, `odbc.rs` | The same statements with a database through ODBC, for run |
| `crates/cobaltite-java/src/CobolSql.java` | The path with answers, in Java. Java refuses a database through ODBC |
| `crates/cobaltite-description/src/opentp1/tx.rs`, `opentp1.rs` | The calls of TX, and `Session::serve`, which makes a service a branch |

## Data and states

An open cursor has `ended_by`, the statement which may have closed it, `closed`, which is set when that is certain (the options say so, and both connections are known), `holds` for `WITH HOLD`, and `connection`: the name behind `AT` or the current connection at `OPEN`, or not known when a statement before any `CONNECT` tells of one made elsewhere. Which connection is current `Connections` tells with answers, and the driver through ODBC (`connection_at`). The value of a host variable names a connection as the text does (`with_values`). A connection which is not known may be any.

| What happens | With answers | Through ODBC |
| --- | --- | --- |
| `COMMIT`, `ROLLBACK` which succeed | `closes_cursors`, by the options and `WITH HOLD`, for the cursors of the connection of the statement | the same |
| The commit of autocommit mode | All open cursors are marked | the same |
| `DISCONNECT`, `CONNECT RESET` | The mode of autocommit is forgotten; all cursors of the connection are marked, also `WITH HOLD`. The same for `COMMIT` and `ROLLBACK` with `RELEASE` | The cursors of the connection are marked, and its prepared statements forgotten |
| `RESET CONNECTION`, `SYNCPOINT` | `RESET CONNECTION` marks all cursors, `SYNCPOINT` those without `WITH HOLD` | Refused |

A marked cursor gives no row. With `ANSI92ENTRY`, `FETCH` of one which is `closed`, or which was never opened, gives -19519 and `24000`. Any other `FETCH` stops the run and asks for an answer, as the pages tell nothing without `ANSI92ENTRY`.

A branch of a transaction of OpenTP1 has a `rollback_only` of its own, which starts as false; after the service the client takes it over.

## Steps

1. The answer or the driver gives the outcome of the statement.
2. An error map replaces it, the SQLCA and `WHENEVER` get it.
3. If it succeeded: `closes_cursors`, `connections_after` (with answers), then `autocommits`, which changes the current connection.

Before 1, a statement whose answer does not tell its SQLCODE goes through `by_its_connection`: -19701 or -19702 when no connection is left, -19702 for the end of a connection which is not there, `USQ072` for `SET CONNECTION` or `AT` with such a name, `USQ130` without `AT` after the current connection ended, `USQ131` for a statement prepared before its connection ended. One without any answer then goes through `without_an_answer` (`USQ064`), and only then gets what `other-sql` says.

## Decisions

- **A cursor which may be closed is never read on by a guess**: the description has to tell. This holds for `COMMIT`, `ROLLBACK` and autocommit mode.
- **An answer which tells the SQLCODE decides it**, also after `DISCONNECT ALL`. Rows alone do not: they are what the database gives, which needs a connection; `other-sql`, which is for statements nobody thought of, does not where the pages give an error. An error of `other-sql` stays.
- **No connection is left only when that is certain**: `CONNECT` of the run named each, and each ended, or `ALL` did. A statement which succeeds before any `CONNECT` tells that another program or the environment made one.
- **`SET CONNECTION` makes no connection**: it names one "specified in a previous CONNECT statement" (yfj1742952516683). One which ended stays so, even where the answer of `SET CONNECTION` says 0.
- **No connection takes the place of the current one which ended**: the page has only the most recent `CONNECT` and `SET CONNECTION`, so `USQ130` refuses at every level.
- **Connections are compared by their name**, that of `AT` as that of `CONNECT ... AS`; `DEFAULT` is the one without a name.

- **An `OPEN` which fails has closed the cursor**, as NOCHECKDUPCURSOR "automatically closes the cursor and then re-opens it" (ssm1742952490517): its entry in the session gets `ended_by` "the failed OPEN" and `closed`, with answers and through ODBC (`closed_by_failed_open`). `FETCH`, `CLOSE`, `GET NEXT RESULT SET` and `DESCRIBE CURSOR` follow from that. The -19516 of CHECKDUPCURSOR and ANSI92ENTRY comes before it and closes nothing, and neither does a -19516 which an answer tells.
- **-19519 is the SQLCODE of a `FETCH` of a cursor which is not open.** The page of `ANSI92ENTRY` has only the SQLSTATE; the default SQLCODE mappings have -19519 for -501 of Db2, which is that error, as they have -19516 for -502.
- **A NULL without an indicator leaves the host variable not known**: the page of `FETCH` has the SQLCODE, the SQLSTATE and the flag, not the value. Each way marks it, and the run ends where the program uses it ([openesql-null.md](openesql-null.md)).
- **Too long a text and a wrong number of values are mistakes of the answer**, not what the database does with them: the run stops.

- **An answer names a host variable, not a parameter**: of an item which stands for two parameters of a call, static or dynamic, `sets` means the one which comes back, with its indicator (`answered_uses`, Java alike). Of two which come back it is refused; and where none comes back (no word, `IN` or `INPUT` on all its uses) it is refused too, as no parameter gives a value back; an element of a host table of a CALL with tables is not refused here, as its answer sets the elements of the rows (BKDBDBESQLS017 of Visual COBOL 11.0). `with` means the one which is sent (`asked_uses`): the result and a parameter with `OUT` are left out by their place. An item which is sent twice with values which differ is refused, and so are two `FILLER` of a group, which have one name. `other-sql` does not hide such a refusal, as the answer fits the statement (`Lookup::Refused`, Java `Refusal`).
- **The way of a parameter is kept with its host variable** (`Host::way`, set by the lowering, read by Java too), not found again in the text. A group is its elementary items, and each has the way of the group. Where OpenESQL has one host variable, a parameter with its name or the result, a group of several items is refused (`no_group_for_one`).
- **The words behind a parameter** are IN, INPUT, INOUT, OUT and OUTPUT for `CALL` (iaq1742951816041 of Visual COBOL 12.0) and for `EXECSP`: dbesql.htm of Net Express 5.1 has them for "a stored procedure", in both statements. `CALL` and prepared calls have CURSOR too, for Oracle (cdz1742952471651: behind a marker "the same as" behind a host variable in static SQL); dbesql.htm has CURSOR only as a parameter of its own, so `EXECSP` does not take it behind one. The page of `EXECSP`, gmc1742952483983, has only OUT and OUTPUT; the grammar takes them all (`argumentMode`). Another word, or a second one, is refused, as it would go as IN without a word: `no_unread_way` of cobaltite-ir for a static call, `unread_way` for a prepared one, Java alike. The unknown of an EXECSP parameter is the one word after it, up to a comma, `WITH` or the end, so a word before another parameter gives one refusal. A word behind an expression says nothing of the host variables in it.
- **The parameters are "a comma separated list, optionally enclosed in parentheses"** (dbesql.htm of Net Express 3.0 and 5.1, Server Express 2.0 and 4.0 SP2), for `CALL` and `EXECSP`. gmc1742952483983 and iaq1742951816041 of Visual COBOL 12.0 draw `(parameter)` and have examples without them for `EXECSP`; neither forbids the other form.
  - `EXECSP`: `[ '(' [ execspArgument (',' execspArgument)* ] ')' (%at (WITH RECOMPILE | eof)) | execspArgument (',' execspArgument)* ]`. The look keeps `(:A), :B` and `(1 + 2) * 3` as expressions (OES-097). `(:N)` alone is the list from now on; its node is the same.
  - `CALL`: `[ '(' [ callArgument (',' callArgument)* ] ')' (%at (callInto | eof)) | (%not INTO) ( callArgument : bareArgument ) (',' …)* ]`. The look keeps `(:A), :B` and `(1 + 2) * 3` as expressions (OES-107) and `CALL P (:N) INTO :R` as a call with INTO (OES-108); `(:N)` alone is the list from now on. `bareArgument` is private: `[ argumentKeyword '=' ] ( hostParameterSpecification | extendedValueExpression ) [ argumentMode ]`. It has no `unknown`: what it does not read stays text of the statement.
  - Only for OpenESQL: for every other precompiler, and without one, a `callStatement` without `(` of its own whose parameters have a host variable is refused with the words `not understood: :N` (OES-099). One without a host variable, `CALL P 5` or `CALL P CURSOR`, goes on as text to the database (OES-101).
  - **Text which the grammar does not read goes to the database as it is**, if it has no host variable (`is_only_text`): the database knows what it is, and the program runs or gets its error. So it is with a word behind the parameters, `CALL P WITH FOO`, `EXECSP P (:N) FOO`, with an answer in the description of the input (OES-102); through ODBC the call is made of its parameters, and `call_of` refuses what is behind them (`CALL P (1) FOO`, `CALL P WITH FOO`, `EXECSP P (:N) FOO`).
  - **`call_of`** of `description/src/sql/odbc.rs`, for both words: the name ends at a space or at `(`, but not in brackets, `[MY PROC]` of SQL Server, nor beside a period, `S . P` (OES-103). What follows it, without `WITH RECOMPILE`, loses its parentheses if the first `(` is closed by the last character; quotes are passed over. So the driver gets one text for each form, `{call P(?, ?)}`. A `CALL` whose closing parenthesis is followed by a comma or an arithmetic operator of `SQL.kg` (`+`, `-`, `*`, `/`, `||`, `CONCAT`) is an expression list, as for `EXECSP`: `CALL P (:A), :B`, `CALL P (1 + 2) * 3` and `CALL P (1 + 2) CONCAT 'x'` (OES-107); any other thing behind the closing parenthesis is refused (OES-102).
  - **A prepared call has the parentheses**, enclosing the whole list (`call_of_dynamic`, for `prepared_call`): its text is "ODBC cannonical stored procedure syntax" (cdz1742952471651), so `{CALL P ?}`, `{CALL P (?), ?}`, `{CALL P (1 + 2) * 3, ?}` and `{CALL P (?), ? OUT}` stay refused, `parameters without parentheses, which the syntax of ODBC for a call in braces has (cdz1742952471651 of Visual COBOL 12.0)` (OES-104).
  - `CURSOR`, a literal and a number are the same parameters with and without parentheses (OES-105): `CURSOR` alone is read as a name and sent, as today.
  - The readers of the nodes, `with_items`, `hosts`, `no_unread_way`, `embedded.rs`, `dataflow.rs`, take them wherever they stand and need nothing.
- **A host variable has no subscript**, nor its indicator, for every precompiler but Pro*COBOL (`Lowerer::no_subscript` of cobaltite-ir, beside the rule of Pro*COBOL): the grammar puts what is in parentheses beside the host variable, and without the check it stands for its whole table. The name of a procedure in `CALL :NAME (...)` is let out, also in the query of `DECLARE CURSOR`, and so is a cast of PostgreSQL, `::NUMERIC(9, 3)`.

## Refusals

- `FETCH` and `CLOSE` of a cursor which is closed or may be: at the statement.
- NULL without an indicator other than in a `FETCH`, and with a cut in the same row through ODBC (`USQ084`); a row of another number of columns than host variables: at the statement which gets the row.
- Dynamic SQL which the pages do not allow, with `other-sql` or through ODBC: at `PREPARE`, `EXECUTE IMMEDIATE` or `EXECUTE`, `USQ064`.
- A statement without a current connection (`USQ130`), at the name of none (`USQ072`), or prepared before its connection ended (`USQ131`): at the statement, before `other-sql`.
- `SQLSTATE` after -19701 and -19702, and `SQLERRMC` (`USQ059`): at the statement.
- `CBLDCTRN` in a service program of an MHP: at the call, `UTP007`. The calls of TX have no such check.

## Known limits

- Not in agreement with the pages: the rows of state `defect`.
- `CLOSE` of a cursor which `COMMIT` or `ROLLBACK` may have closed gets what `other-sql` says.
- `RESET CONNECTION` and `SYNCPOINT` are not done through ODBC yet.
- The pages disagree on the SQLSTATE of `NOCHECKSINGLETON`, and on `TXBEGIN` in an MHP: rows of state `unsettled`.
