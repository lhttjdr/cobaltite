# Calls and positioned statements in dynamic SQL of OpenESQL, through ODBC

Cases: [cases/openesql-odbc-dynamic.tsv](cases/openesql-odbc-dynamic.tsv), `ODY-`. What a user sees: [openesql.md](../docs/using/input/openesql.md).

## Purpose and limits

`PREPARE`, `EXECUTE`, `EXECUTE IMMEDIATE` and the cursor of a prepared statement take a call of a stored procedure, and an `UPDATE` or `DELETE` with `WHERE CURRENT OF`, with a database through ODBC. It runs with `run`. Compiled programs have no driver for ODBC, and Java refuses the ODBC kinds. With the answers of a description a call in dynamic SQL takes `sets`, in every way of running (`OES-066` to `OES-073` of [cases/opentp1-openesql.tsv](cases/opentp1-openesql.tsv)): `gives_back` tells which markers get a value, and a call with one needs an answer.

Only PostgreSQL is checked. The call for the other servers is the escape sequence of ODBC, as of a static `CALL`.

## What the pages say

| Page | What it settles |
| --- | --- |
| cdz1742952471651 (VC 12.0 en) | A `CALL` can be prepared and executed; the words after a marker are "the same as their use after host variable parameters in static SQL"; "The whole call statement must be enclosed in braces"; `FOR` on `EXECUTE` limits the rows of tables |
| esh1742952471732 (VC 12.0 en) | The example: `DECLARE c1 SCROLL CURSOR FOR dsql2 FOR READ ONLY`, `{call mfexecsptest(?)}`, `OPEN USING`, `FETCH` to 100 |
| yiw1742952217328 (VC 12.0 en) | The result sets are "forward only read only"; one needs a cursor |
| xhp1742952515067, jmt1742952515913, ezh1742952515167 (VC 12.0 en) | One host variable for each marker; no host variable in the text; no marker in `EXECUTE IMMEDIATE`, whose rows are discarded with +1 |
| HRDBRHESQL0L (VC 11.0 ja) | `CLOSE` of the cursor of a call gives the return value and the output parameters |

No page says what a `CALL` without braces gives, so it is refused.

## Parts

| Place | What it does |
| --- | --- |
| `crates/cobaltite-description/src/sql/odbc.rs`, `dynamic_call` | Tells whether a text is a call, and gives what is between the braces, which `call_of` takes apart as that of a static `CALL` |
| `Odbc::prepare_call` | Keeps the name at its connection, for USQ065 and USQ131. Nothing goes to the driver |
| `to_odbc.rs`, `dynamic_call_allowed` | What is refused at `PREPARE` and `EXECUTE IMMEDIATE` |
| `to_odbc.rs`, `called_procedure`, `receiving`, `closed_call` | One way for static and dynamic calls. They take the place of the host variable of each parameter: by the order of its appearances in the text for a static statement (`places_of`), by its position in `USING` for a dynamic call. `Answer::back` gives the values back by these places, not by names, as one item can stand for two parameters with an indicator each |
| `Odbc::call_discarding` | A call of `EXECUTE IMMEDIATE`: no parameter needs a host variable, and only the row of a function which returns a set (`pg_proc.proretset`) is a result set |
| `sql.rs`, `Session::called_cursors` | The host variables of `OPEN ... USING` of a call, for `CLOSE`; with the answers of a description too. Java: `Open.called` |

## Decisions

- **`PREPARE` sends nothing.** psqlODBC has no procedures in the escape sequence, so the text for PostgreSQL is made of the parameters and their values (`text_of_call`). An error which a driver could tell at `PREPARE` comes at `EXECUTE`; ODBC allows both.
- **What only comes back is not read** before the call, as with a static `CALL`.
- **`CLOSE` uses the addresses which `OPEN` had** (`Memory::lasting`): the driver gets them at `OPEN`. Storage which is gone is refused before the cursor is closed.
- **USQ064 has no level for a call.** At `unguaranteed` another text goes to the driver as it is; that of a call does not, and which item a value comes back to would be a guess.
- **`EXECUTE IMMEDIATE` discards what comes back**: "any results returned from this statement are discarded". Its +1 is for "rows returned", which are those of a query. The row in which PostgreSQL gives the OUT and INOUT parameters, or the one result of a function, is a matter of its driver: the same procedure gives no result set with a driver which binds them. So it is 0. Of several functions which fit, some with a set, PostgreSQL alone knows which one it runs: refused, and a cursor for the prepared call does it.
- **A result set of `EXECUTE` is refused**: `EXECUTE IMMEDIATE` discards it, as its page says; for `EXECUTE` the page has only that it is not permitted, which is USQ112 as for a static `CALL`.
- **`SCROLL` with `FOR READ ONLY` is taken**, as the example has it, and opens a cursor which only goes forward. A static call does not take it, as no page shows it there.

- **A positioned statement in dynamic SQL goes to the current connection as it is written**, and the driver answers. The pages say of the embedded statement only that the connection switches to that of the cursor (bmh1742952517431, fut1742952514698); the static one is refused for a cursor which is not open, the dynamic one gets the error of the driver. With tables in `USING` it is refused, as these pages do.

## One item for two uses

An item can stand for two uses of a statement, each with an indicator of its own, `:N:IA, :N:IB`. Which use a value belongs to is known by its place, never by its name:

- `uses` of a statement and of a cursor are in the order of the text; the lowering puts the result of a cursor of `:R = CALL F(...)` first, as the text has it (`declared_cursor` of cobaltite-ir).
- For a `CALL` which is a statement the result is in `into`, and `places_of` takes it first.
- `USING` and an SQLDA go by their position.
- Which way a value goes is in `Host::way`, of the use.
- The text for the database has the items of a group in place of its name, `:G.GA OUT, :G.GB OUT` for `:G OUT` (`with_items` of cobaltite-ir, `Sql::sent`); an answer is found by the text as it is written.

ODY-070 to 077 have each kind of statement with one item twice, ODY-091 to 093 with a group.

## Known limits

- A cursor which `COMMIT` or `ROLLBACK` closed for the program keeps its statement of ODBC until it is opened again or its connection ends. PostgreSQL takes no positioned statement for it then; whether the driver of another server would is not checked.

## Affected

Only programs which were refused at `PREPARE` or `EXECUTE IMMEDIATE`.
