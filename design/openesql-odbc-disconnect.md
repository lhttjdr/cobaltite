# DISCONNECT of OpenESQL through ODBC

Cases: [cases/openesql-odbc-disconnect.tsv](cases/openesql-odbc-disconnect.tsv), `ODD-`. What a user sees: [openesql.md](../docs/using/input/openesql.md). Sequences with the answers of a description are in [opentp1-openesql.md](opentp1-openesql.md).

## Purpose and limits

`EXEC SQL DISCONNECT [name | ALL | CURRENT | DEFAULT] END-EXEC` with a database through ODBC. It ends connections as `CONNECT RESET` does, and both go one way in the code. With the answers of a description it runs already, and nothing changes there. Compiled programs have no driver for ODBC, and Java refuses the ODBC kinds.

## What the pages say

| Page | What it settles |
| --- | --- |
| iij1742952484981 (ED 12.0 en) | The four operands; "all cursors opened for that connection are automatically closed"; `CURRENT` is the last connection made or the one of `SET CONNECTION`; `DEFAULT` is the one made without a name. Nothing about the open transaction |
| bcj1764777205979 (ED 12.0 en) | `CONNECT RESET` "resets (disconnects)" a connection. Nothing about the open transaction |
| sbt1742952477048 (VC 12.0 en) | What a program does not commit, by `COMMIT` or `SQL(AUTOCOMMIT)`, "is not saved to the data source"; the page does not name the statement which ends it |
| fim1742952483467 (ED 12.0 en) | NOAUTOCOMMIT is the default |
| hqm1742952528237 (VCM 12.0 en) | -19702 for a connection which is not there |

No page says in so many words whether `DISCONNECT` commits or rolls back. The evidence points to a rollback; the search is in `docs/evidence/sql.md`, "OpenESQL: changes without COMMIT at DISCONNECT, CONNECT RESET and the end of a run".

## Parts

| Place | Change |
| --- | --- |
| `crates/cobaltite-description/src/sql/odbc.rs` | `Reset` gets `Named(String)`, in upper case as `CONNECT` keeps it. New `disconnect_form(text, host) -> Result<Reset, String>` beside `set_connection` |
| `crates/cobaltite-description/src/sql/to_odbc.rs`, `odbc_connect` | The arm `Connect::Reset` becomes the method `ended_connections(s, reset, by)`, with `by` as `"CONNECT RESET"` or `"DISCONNECT"`. It is the one place which ends connections through ODBC |
| the same, `odbc_answer` | `DISCONNECT` is handled above the gate of the current connection, behind `CONNECT` and `SET CONNECTION`: `odbc_disconnect(s, values)` |
| `Driver::disconnect` | None: it closes the cursors, frees the statements, rolls back and disconnects |
| `crates/cobaltite-rules/unspecified/sql.toml`, `Unspecified.java`, `docs/unspecified-behaviour.md`, `docs/unspecified-inventory.tsv` | The texts of USQ058 and USQ055, see "The points" |

The lowering, the runtime, Java, check, lint and the graph need no change: `DISCONNECT` is an `Execute` with its text, and its host variable is one of the statement.

## Steps

`odbc_disconnect`:

1. If there is no connection at all: -19702, "Attempt to close non-existent connection". This is before the operand is read, so a host variable is not asked for then.
2. `disconnect_form` takes the text apart by `tokens`:
   - no operand, or `CURRENT`: `Reset::Current`; `ALL`: `Reset::All`; `DEFAULT`: `Reset::Default`;
   - else one name, a word, a literal or a host variable: `Reset::Named(value(token, host)?.trim().to_uppercase())`. The words above are operands only without quotes. Behind the name of a host variable its indicator may follow, the only way for it to be NULL. A literal or a host variable with `DEFAULT` names the connection `DEFAULT`, as in `SET CONNECTION`;
   - more than one word, which the grammar takes as `ALL SQL`: refused, see "Refusals".
3. `ended_connections(s, reset, "DISCONNECT")`.

`ended_connections`, for both statements, in this order:

1. `Current` without a current connection, while others are open: USQ130.
2. The names: the current one; `DEFAULT` or the name, if there is a connection of it; or all. None: -19702. The other connections and the current one stay as they are.
3. The changes of all these connections are asked for. If one has some, it is the point USQ058, decided once for the statement, before any connection ends. Refused, nothing is closed. Accepted, the notice is given once and the changes are rolled back.
4. Each is disconnected; the first error of the driver ends the loop and is the result (-10000).
5. Every cursor of the connections which are gone gets `ended_by = Some(by)` and `closed = true`, also one which a `COMMIT`, a `ROLLBACK` or the commit of autocommit mode marked before, and one WITH HOLD. Which cursors these are tells the connection of the session (`Open::connection`), not the driver: that has closed a cursor already whose second `OPEN` failed, while the session still has it as open. A connection at which the driver gave an error in step 4 has lost its cursors too, so they are marked as well; those of the connections after it are left as they are. The prepared statements of the connections which are gone are forgotten and noted with `by`, for USQ131.

After it the current connection is none if it was one of them; else it stays. So `DISCONNECT B` of the current one and then `DISCONNECT A` both give 0.

## The points

USQ058 is about both statements now. Its code, its name and its only value `rollback` stay, as programs' settings use them; refused is the default.

- `what`: "DISCONNECT or CONNECT RESET of OpenESQL through ODBC without AUTOCOMMIT of a connection with changes which no COMMIT or ROLLBACK ended; Cobaltite rolls them back"
- `why` of `unguaranteed`: "the pages of DISCONNECT and CONNECT only say that the connection is closed with its cursors (iij1742952484981, bcj1764777205979); that changes without COMMIT are not saved is said without naming the statement which ends them (sbt1742952477048), and the release notes of Visual COBOL 10.0 call a rollback at a disconnect after a COMMIT unwarranted; one example is of use only if they stay (bmh1742952517431)"
- `searched`: the pages there, with sbt1742952477048, fim1742952483467, obl1742952483734, the release notes of Visual COBOL 10.0 (02731137) and the examples bmh1742952517431, yfj1742952516683, jmt1742952515913, xoy1742952517047 and fwb1742952468271 of 12.0 added. "leaves a transaction to the driver" becomes "refuses a connection with an open transaction (SQLSTATE 25000), so OpenESQL has to end it".

USQ055, the end of a run, keeps its value and its behaviour. Its `why` and `searched` get the same pages, and "ODBC leaves it to the driver" goes, for the same reason.

It is no point, and the statement gives 0:

- after `COMMIT` or `ROLLBACK` with nothing changed since;
- with AUTOCOMMIT, by the directive, ESQLVERSION=2.0 or TRANSACTION=AUTO;
- when PostgreSQL says that the transaction wrote nothing: only queries, an `UPDATE` of no row, an `INSERT` which failed as its value cannot be converted.

The other servers cannot be asked, so any statement since the last `COMMIT` counts there, a query too, as for `CONNECT RESET`.

A statement which failed is no rule of its own: PostgreSQL is asked whether the transaction has an id. A value which cannot be converted fails before one is given, so it is no point. An `INSERT` which fails on a duplicate key after a query has got one, which the savepoint of the driver does not take back, so it is the point, with the words that it wrote or locked rows.

## Decisions

- **Refused by default, also for the examples of the vendor which change data and disconnect without COMMIT.** Which of both the program gets decides whether its data are there afterwards.
- **`commit` is no value of the point.** Only one example speaks for it, and a text of the vendor speaks against it.
- **One method for both statements**, with the word of the statement as an argument, so that they cannot differ. The pages give them the same effect.
- **All cursors, also those already marked.** The page closes "all cursors opened for that connection", and with answers it is so already. A cursor which only may have been closed is closed for certain then.
- **Above the gate of the current connection**, as a name needs no current connection. Left below it, `DISCONNECT A` after `DISCONNECT B` would be refused with USQ130.
- **The statement is no `Connect` form**: `connect_form` reads `CONNECT`, and its messages name that page.

## Refusals

All when the statement runs, with nothing closed and the SQLCA untouched:

| What | Words |
| --- | --- |
| Changes, USQ058 | `not supported: DISCONNECT with {changes}, as no page of OpenESQL says whether DISCONNECT commits or rolls them back: {text}`; for the other statement `CONNECT RESET` at both places, as now |
| No current connection, USQ130 | the words of `no_current` |
| `DISCONNECT ALL SQL` | `not supported: DISCONNECT with more than one word behind it, as the page has only a name, ALL, CURRENT or DEFAULT (iij1742952484981): {text}` |
| A host variable which is NULL | `not supported: the host variable H of DISCONNECT is NULL: {text}` |

## What changes for programs

Only programs change which stop today at `DISCONNECT` with "not supported with a database through ODBC yet: this statement": they go on, or stop with USQ058 or USQ130. `DISCONNECT` without any connection stays -19702.

`CONNECT RESET` keeps its words and its steps but one: step 5 also takes the cursors which were already marked. This shows only with ANSI92ENTRY, at a `FETCH` after `CONNECT RESET` of a cursor which the commit of autocommit mode may have closed: it gives -19519 and 24000, where the program stops today with "which is not open".

After `DISCONNECT` or `CONNECT RESET` of the current connection, `FETCH`, `CLOSE` and `GET NEXT RESULT SET` of a cursor at another one run, by the gate of [openesql-describe-cursor.md](openesql-describe-cursor.md), "Through ODBC", step 1. ODD-031 rests on it (`SqlAction::at_its_cursor`).

No program which runs today stops.

## Tests

- In `crates/cobaltite-interp/tests/sql/cases.rs`, beside `connect_reset_with_changes_through_odbc_usq058`, with the page IDs iij1742952484981, bcj1764777205979, sbt1742952477048 and fim1742952483467 in the names or comments.
- `statements_without_a_connection_through_odbc_hqm1742952528237` has `DISCONNECT` without a connection.
- `disconnect_form` has a unit test in `odbc.rs`, without a database.
- `connect_reset_and_connection_texts_of_openesql_bcj1764777205979_hqm1742952528237` also asks that the notice of USQ058 names sbt1742952477048.
- The rows with "PostgreSQL:" in front need a real PostgreSQL (`tools/odbc-test.sh`); without one they say that they were skipped. That nothing is closed before a refusal (ODD-009, ODD-012, ODD-022) shows only in the code: the run ends there.

## Docs which change with the code

In English, Chinese and Japanese: `docs/using/input/openesql.md` (the list below `CONNECT` in "What runs through ODBC": the operands, the cursors, USQ058 for both statements, and what to do: `COMMIT` or `ROLLBACK` before it, or `SQL(AUTOCOMMIT)`; and the line of `EXECUTE` after `CONNECT RESET` of its connection, USQ131, which gets `DISCONNECT` too), `docs/unspecified-behaviour.md` (USQ058 and USQ055), and `docs/dialects/compatibility/README.md` (the row of OpenESQL).

## Known limits

- An error of the driver in the middle of `DISCONNECT ALL` leaves the connections before it closed and the others open.
- `RELEASE` of `COMMIT` and `ROLLBACK`, `RESET CONNECTION` and `SYNCPOINT` are not done through ODBC yet.
