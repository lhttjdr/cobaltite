# SELECT INTO host tables of OpenESQL

## Purpose and limits

`SELECT ... INTO :table ...` of Micro Focus OpenESQL (dialect MF with `$SET SQL`, `sql = "openesql"` or
`$SET SQL(...)`) with one or more host tables and an optional `FOR :host_integer`, with the answers of a
description of the input (`run`, compiled programs and Java) and with a database through ODBC (`run` only:
compiled programs have no ODBC driver, Java has no ODBC).

This area settles `USQ085` (the statement finds more rows than the elements it is for) and `USQ086` (it
finds some rows, but fewer than its elements). `USQ085` is retired. `USQ086` remains a point, with a value
for `unguaranteed` only (`0-00000`). Everything else stays as it is: single-row `SELECT INTO` (including
its refusal with `CHECKSINGLETON` and `ANSI92ENTRY`), `SELECT INTO` of Pro*COBOL (`oracle`), INSERT, UPDATE
and DELETE with host tables (`USQ087`), FETCH into host tables (`USQ089`, another slice), EXECUTE and CALL
with host tables, `FOR` of 0 or less (`USQ103`), and the cut points `USQ081` to `USQ084`.

Cases: [cases/openesql-host-tables.tsv](cases/openesql-host-tables.tsv), `USQ-151` to `USQ-155`. What a
user sees: [openesql.md](../docs/using/input/openesql.md) in the three languages.

## What the pages say

Pages read (`reference/micro-focus`):

- `ahi1742952516498` (VC 11.0 en and VC 12.0 en: the table without a DIALECT=MAINFRAME row; ED 11.0 en and ED
  12.0 en: with DIALECT=MAINFRAME -811, 21000, W), `HRDBRHESQL0T` (VC 11.0 ja: no DIALECT row; ED 11.0 ja:
  with the DIALECT=MAINFRAME row), `lld1742952467952` (Host Arrays, VC 12.0 en), `dbhost.htm` of SE 4.0 SP2
  and SE 5.1 WP2, `iaf1742952518103` (The SQLCA Data Structure, VC 12.0 en), `HRDBRHSQLO0B` (CHECKSINGLETON,
  ED 11.0 ja), `HRDBRHSQLO05` (ANSI92ENTRY, ED 11.0 ja), `HRDBRHESQL0I` (FETCH, VC 11.0 ja),
  `hqm1742952528237` and `fne1742952527671` (VCM 12.0 en). `withSelectStatement` in the lowering
  (`crates/cobaltite-ir/src/sql.rs`) takes host tables in `WITH ... SELECT ... INTO` as `SELECT` does.

Sentences the design rests on:

- `ahi1742952516498`: "The array will be populated up to either the maximum size of the array, the value
  of host_integer or the number of rows returned, whichever is the smallest." Then: "If SELECT INTO returns
  more rows from the database than the statement in the application is able to accept, OpenESQL returns the
  following for each of the specified directives": CHECKSINGLETON SQLCODE = -811 SQLSTATE = 21000 SQLWARN4 =
  W; NOCHECKSINGLETON 0, 00000, space; DIALECT=MAINFRAME -811, 21000, W; ANSI92ENTRY -1, 21000, W; with none
  of them: SQLCODE = +1, SQLSTATE = 21000, SQLWARN4 = W. (The table with the DIALECT=MAINFRAME row is in ED
  11.0/12.0 en; VC 11.0/12.0 en has the same table without that row.)
- `lld1742952467952`: "If the number of rows available is more than the number of rows defined in an
  array, a SELECT statement returns the number of rows defined in the array, and an SQLCODE message is
  issued to indicate that the additional rows could not be returned."
- `dbhost.htm` (SE 4.0 SP2, array example with `display sqlerrd(3)`): "In this example, up to 25 rows (the
  size of the array) can be returned by the SELECT statement. If the SELECT statement could return more than
  25 rows, then 25 rows will be returned and SQLCODE will be set to indicate that more rows are available but
  could not be returned." `HRDBRHESQL0T` (VC 11.0 ja, and ED 11.0 ja with the DIALECT row): the same array
  sentence and the same directive table.
- `HRDBRHSQLO0B` and `HRDBRHSQLO05`: ANSI92ENTRY gives -1, 21000 and SQLWARN4 W only when neither
  CHECKSINGLETON nor NOCHECKSINGLETON is specified; with NOCHECKSINGLETON it stays 0, 00000, nothing; with
  CHECKSINGLETON -811, 21000, W.
- `iaf1742952518103`: "SQLERRD(3) The number of rows affected." SQLWARN4 is blank or "W"; SQLWARN0 with any.

The reading of `USQ085` (P1): the directive table speaks of "more rows ... than the statement in the
application is able to accept". Together with the two sentences around it and with `lld1742952467952` and
`dbhost.htm`, what the statement is able to accept is the elements of its host tables which it is for, the
smaller of the size of the tables and `FOR` (`row_count`). So:

- rows = n: no warning, 0, 00000, SQLERRD(3) n;
- rows = n + 1 (or more): the tables get the first n rows, the ending is the row of the directive table,
  and SQLERRD(3) is n, the rows put into the tables ("the number of rows affected"); the 30 rows of
  `dbhost.htm` into 25 elements give 25 and SQLERRD(3) 25;
- `FOR m` with m < n (of n elements): the statement is able to accept m, so the same applies with m in place
  of n;
- the row `DIALECT=MAINFRAME` is not reached: `DIALECT` is an option of Enterprise Developer (HCOSS, HCOPG)
  and `SQL(DIALECT=...)` is refused when the program is lowered, as an option which OpenESQL does not have
  (`HRDBRHSQLO03`). This slice adds no `DIALECT` option; `DIALECT=MAINFRAME` is the ED 11.0/12.0 row of
  `ahi1742952516498` and of ED 11.0 ja `HRDBRHESQL0T`, and is not reached.
- `WITH ... SELECT ... INTO` host tables is accepted by the lowering (`withSelectStatement`) and is a
  `SELECT` of OpenESQL; it gets the same rule as `SELECT`, in every path. The guard `open_esql_select`
  takes the first word `SELECT` or `WITH` after an optional `FOR :n` (USQ-154: `FOR` of the statement is
  the smaller of it and the tables); `selected_anyway` takes `SELECT` and `WITH` for Pro*COBOL.

`USQ086`: no page gives the SQLCODE of a `SELECT INTO` host tables which finds some rows, but fewer than
the elements it is for. Checked: all the pages above (they speak of more rows or of the rows filled, not of
a shorter count), the SQLCODE list `hqm1742952528237` (+100 is for no row only), `HRDBRHESQL0I` (100 when
there are no more rows), `dbhost.htm` of SE 4.0 SP2 and 5.1 WP2, and the web searches recorded in
[docs/evidence/README.md](../docs/evidence/README.md): 2026-12-25 (Yahoo! JAPAN), 2026-12-30 (the threads of
community.rocketsoftware.com; thread 13632 is the code of the OpenESQL Assistant, which takes rows only while
SQLSTATE is below 02000, and has no SQLCODE for a shorter batch) and 2026-12-31 with headless Firefox (Bing
en and zh, Yahoo! JAPAN ja and zh; Google timed out and DuckDuckGo gave a challenge; no page or run gives the
SQLCODE of a shorter batch). The decision D5 gives 0 and 00000 at
`unguaranteed`, with no warning. Zero rows stays 100 and 02000, and n rows stays 0, 00000, no warning.

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/sql.rs` | `Executing::answered`, the branch `s.into.iter().any(h|h.occurs.is_some())`; `several_rows`, the one place for INTO with tables with answers (run and compiled programs); `row_count`; `decide_at`, `refused_at`; the helpers `open_esql_select` (the guard: `SELECT` or `WITH`, after an optional `FOR :n`), `open_esql_tables_more` and `open_esql_tables_fewer` |
| `crates/cobaltite-description/src/sql/to_odbc.rs` | `selected_into_tables`, the same statement through ODBC (run only); the `done` check of `odbc_answer` accepts `WITH` too (after `without_for`); the same two helpers |
| `crates/cobaltite-java/src/CobolSql.java` | the branch of `into` with tables in `Executing`, `severalRows`, and Java copies `openEsqlSelect` (the guard), `openEsqlTablesMore` and `openEsqlTablesFewer` of the helpers, and static `refusedAt` |
| `crates/cobaltite-java/src/Unspecified.java` | generated by the registry (`COBALTITE_WRITE_UNSPECIFIED=1`) |
| `crates/cobaltite-rules/unspecified/sql.toml` | `USQ085` in `[retired]` and its old name in `[retired-names]`; `USQ086` with `values = ["0-00000"]` and `[USQ086.unguaranteed]` |

`run` and compiled programs share `cobaltite-description`; ODBC is in `run` only (`cobaltite-native` has no
`odbc` feature). Java has its own implementation of the answers path and no ODBC.

## Data and states

`n`: the number of elements the statement is for, from `row_count(s, None)`: the smallest of the table size
and `FOR :host_integer` for OpenESQL; `FOR` of 0 or less is handled by `none_processed` before this branch
(`USQ103`, unchanged). Both host tables and single host variables cannot be mixed (grammar and lowering).

The ending of `open_esql_tables_more(s)`:

| Directives of the statement | SQLCODE | SQLSTATE | SQLWARN4 | `warnings` |
| --- | --- | --- | --- | --- |
| none, no ANSI92ENTRY | +1 | `21000` | W | `[4]` |
| CHECKSINGLETON | -811 | `21000` | W | `[4]` |
| NOCHECKSINGLETON | 0 | `00000` | space | `[]` |
| ANSI92ENTRY, neither CHECKSINGLETON nor NOCHECKSINGLETON | -1 | `21000` | W | `[4]` |

`check_singleton: Some(true)` is CHECKSINGLETON, `Some(false)` NOCHECKSINGLETON (the last of the two
options in the directive wins, as the options parser sets it); `ansi92_entry` only counts when
`check_singleton` is `None`. This is the same match as `single_row`, which stays as it is.

Both helpers return a fresh `Ending`: `Ending::default()` with `code`, `state` and `warnings` set. Every
other field is its default: `message`, `message_chars`, `rows`, `rowid`, `offset`, `offset_in`,
`rows_not_known` and `message_not_known` are `None`, `from_database` is `false`.

**Decision for the answers path (and Java).** An answer without `sqlcode` (`!a.tells_code`) can still carry
other ending keys: `sqlstate`, `message`, `row-count`, `rowid`, `parse-offset` and `sqlwarn` (`Ending::set`
of `crates/cobaltite-description/src/lib.rs`; tried: `rows = 3` without `sqlcode`, `sqlstate = "21000"`,
`message`, `row-count = 9`, `sqlwarn = [2]` into three elements prints SQLSTATE `21000`, SQLWARN0 W and
SQLERRD(3) 9). The decision is the one of [opentp1-openesql.md](opentp1-openesql.md): an answer tells the
ending only by its `sqlcode`. So when the rule sets the ending (more rows without `sqlcode`, with
`open_esql_tables_more`; 1..n-1 rows accepted at `unguaranteed`, with `open_esql_tables_fewer`) the fresh
`Ending` replaces all of the answer's ending fields: `state`, `warnings`, `message`, `message_chars`, `rows`,
`rowid`, `offset`, `offset_in`, `rows_not_known`, `message_not_known` and `from_database` (false); none of
them is kept. An answer with `sqlcode` (`a.tells_code`) keeps its ending fields as today (the answer wins).
With n rows the ending is the answer's as today (the example above keeps `21000`, W and SQLERRD(3) 9); with
0 rows only `code` becomes 100 where it was 0, the other fields of the answer as today.

In the ODBC path the caller keeps `from_database` from the answer `self.called` made (`Answer::of_database`
has it `true`): `Ending { from_database: answer.ending.from_database, ..ending }`, so
`Executing::by_database` (line 3203), `giver()`, the message of a value error and the SQLSTATE of a code
without one still say "the database". The driver's row count and message of `called` are replaced like the
answer's keys above: the page's SQLCODE, SQLSTATE and SQLWARN4 replace them, and SQLERRD(3) is the count
from `Result2.count` (n). The records of the fetch of the kept rows are still collected with `d.of_row(k)`
for `k < n` and stay in `session.odbc_records` (through `self.called`) as today; the answer ending built
from them is replaced, so they are not in the SQLCA (a cut in a kept row is seen by `self.cells` and
`with_cut`, which is `USQ084` when the ending has a code or warning). In Java the helper returns an `Ending`
with `code`, `state` and `warnings` and all other fields default, replacing the answer's fields likewise.

`open_esql_tables_fewer(s, given, n, text)` returns an `Ending` of 0, `00000`, no warning and notes the
notice of `USQ086=unguaranteed`; at the default and at `measured` it refuses. Its place text is the one
`selected_into_tables` has today:

`not supported: a SELECT INTO which finds {given} rows for the {n} elements of its host tables which it is for, as no page gives its SQLCODE then (SELECT INTO, HRDBRHESQL0T of Visual COBOL 11.0): {short text}`

followed by the text of `refused_at(decision, place)`, with the code, the name, the class, the searched
text and the levels ("no level accepts it" at the default, and at `measured` "measured was asked, but no
source may be measured for MF; no level accepts it").

`USQ086` in `sql.toml`: `values = ["0-00000"]`; `[USQ086.unguaranteed]` with `value = "0-00000"` and a
`why` that says that no page gives the SQLCODE, that 0 and 00000 are what a SELECT INTO of one row gives,
and that no warning is set. `USQ085` moves to `[retired]` with the pages which settle it;
`"unspecified.sql.openesql-select-into-tables-more-rows" = "USQ085"` in `[retired-names]`.

## Steps

### With the answers of a description (run, compiled and Java)

1. The table branch of `Executing::answered` (sql.rs, `_ if s.into.iter().any(|h| h.occurs.is_some())`)
   takes `n = row_count(s, None)` and calls `several_rows(s, a, n, description)`. The call
   `lacks(a, "sqlcode", "there are less rows than in the tables")` before it is kept for every statement
   except OpenESQL (`s.open_esql.is_none()`), so Pro*COBOL and Db2 keep their words.
2. `several_rows`:
   - `a.rows` is `None` (an error without rows): as today (rows empty; count as today).
   - `a.rows` has more than `n` rows:
     - `selected_anyway` (Pro*COBOL `SELECT_ERROR=NO` with `ORDER BY`) is asked first, as today; for
       OpenESQL it returns `None`.
     - OpenESQL `SELECT` or `WITH` (`open_esql_select`: `s.open_esql.is_some()` and the first word of
       `s.text` is `SELECT` or `WITH`, or `SELECT` or `WITH` after `FOR :n`): if the answer has no `sqlcode`
       (`!a.tells_code`), the ending is
       `open_esql_tables_more(s)` (which replaces all the answer's ending fields, per the decision above);
       if it has one, the ending is the answer's (the decision of [opentp1-openesql.md](opentp1-openesql.md):
       an answer which tells the SQLCODE decides it). The rows are the first `n`; `count` is `Some(n)` when the ending has
       no error or the answer had no `sqlcode` (the directive -811 and -1 still put n rows into the
       tables, and SQLERRD(3) is "the number of rows affected"); otherwise as today. Return `Result2`
       here. The extra rows are not looked at, so no value of them is checked or cut.
     - Otherwise the harness error stays: `the answer in line N of the description of the input has X
       rows, but this statement gets n: ...`.
   - `a.rows` has at most `n` rows:
     - OpenESQL `SELECT` or `WITH`, `1 <= rows.len() < n` and `!a.tells_code`: ending =
       `open_esql_tables_fewer(s, rows.len(), n, &short(&s.text))?` (replacing all the answer's ending
       fields, per the decision above). The refusal is returned here, before `put_row` sets any host
       variable.
     - Else where `rows.len() < n && !a.tells_code`: `ending.code = not_found(description, s)` (0 rows
       give 100; state as today gives 02000).
     - `count`: `ending.code >= 0 || s.oracle.is_some() && a.rows.is_some() || s.open_esql.is_some() &&
       !rows.is_empty()` -> `Some(rows.len())`. The last part makes SQLERRD(3) n after an ODBC answer with
       CHECKSINGLETON or ANSI92ENTRY (code negative, rows n).
3. `Executing::put_row` runs as today on the rows which remain; for a cut in a row of the tables the
   answers path is as today (no new rule).
4. An answer with rows and a negative `sqlcode` is still refused before this (`the answer in line N ...
   has rows and an error, which only SELECT INTO and FETCH of Pro*COBOL into host tables have`): an answer
   which tells a negative SQLCODE with rows is not a valid answer of OpenESQL (Java line 9771 likewise).

### Through ODBC (`selected_into_tables`, run only)

1. `n`, `db.open(SELECTED, t, p)`, `as_doubles`, fetch up to `n + 1` rows (unchanged).
2. `db.close`, the driver's error goes to `self.called(s, Err(e), None)` (unchanged).
3. In the fetch loop, the records of a fetched row `k` (from 0) are added to `warnings` with `d.of_row(k)`
   only while `k < n`; the row `n + 1` (k = n) only tells that there are more and has no records collected.
   Then `more = rows.len() > n`: if so, `rows.truncate(n)`. The extra row is dropped before the cells are
   fitted, so its values are not checked and no cut of it is looked at.
4. If `1 <= rows.len() < n`: `open_esql_tables_fewer(s, rows.len(), n, &text)?` before the cells are fitted
   (the refusal of the default, and of `measured`, comes before the values of the rows are looked at;
   through ODBC the driver has run the query and fetched its rows, as today's refusal does).
5. Fit the cells of the kept rows (`self.cells`, which may refuse `USQ088` or a value error as today).
6. `let mut answer = self.called(s, Ok(called), Some(cells))?;` then set the ending (keeping the answer's
   `from_database`, `true` for `Answer::of_database`):
   - `more`: `answer.ending = Ending { from_database: answer.ending.from_database, ..open_esql_tables_more(s) };`
   - fewer accepted: `answer.ending = Ending { from_database: answer.ending.from_database, ..ending from step 4 };`
   - else if `found == 0 && answer.ending.code == 0`: `answer.ending.code = 100;` (unchanged).
7. `with_cut` as today: a cut in a kept row together with a non-zero code or warning is the point `USQ084`
   (refused at the default, as for single-row SELECT INTO with +1, 21000 and SQLWARN4); with
   NOCHECKSINGLETON the ending is 0 so a cut gives +1, 01004 and SQLWARN1.
8. Return the `Answer` (it tells its code: `Answer::of_database`); the table branch of `answered` then runs
   `several_rows` with rows `n`, fewer or 0, which keeps the ending, and `count`, which is `n` (or the rows
   given) by the condition in step 2.

### Java

`CobolSql.java`: the table branch of `Executing` applies the `lacks("sqlcode", ...)` only when
`s.openEsql == null`; `severalRows` does steps 2 of the answers path with static copies
`openEsqlTablesMore(Sql s)` and `openEsqlTablesFewer(Sql s, int given, int n, String text)`. The decision of
`USQ086` in Java is taken from `s.unspecified` (as Rust `decide_at` from `s.unspecified`) with a static
`refusedAt(Sql s, String code, String place)` next to the existing instance method; `noted(d)` is static
already. Java has no ODBC path.

## Decisions

- **`USQ085` is settled by the pages**: the reading of "the statement is able to accept" as the elements the
  tables are for (P1). Bounded by rows = n, n + 1 and `FOR m < n` (rows USQ-151, USQ-154).
- **The five directive outcomes are exact** (P2: default, CHECKSINGLETON, NOCHECKSINGLETON, ANSI92ENTRY and
  SQLERRD(3) = n); the precedence of the directives is the one of `single_row` and of `HRDBRHSQLO0B` /
  `HRDBRHSQLO05`; `DIALECT=MAINFRAME` is not reached (option refused at lowering).
- **`USQ086` at `unguaranteed` is 0 and 00000** with no warning (D5, P4); an answer which tells its `sqlcode`
  keeps its ending; 0 rows stays 100 and 02000; n rows stays 0, 00000, no warning.
- **An answer which tells `sqlcode` decides the ending also when it has more rows than n**, as for fewer;
  its rows are cut to the first n and SQLERRD(3) is n. It is the existing decision of OpenESQL answers
  ([opentp1-openesql.md](opentp1-openesql.md), Decisions).
- **`USQ085` is retired and its code is not reused**; the old long name is in `retired-names` (P8). A
  project or command line which still names either is refused when the policy is read, with
  `<the code or name written> is no longer a point, so remove this setting: <reason>` (`code_of` prints
  `{key}`, the code for a setting by code and the old long name for one by name).
- **No new refusal stops a valid program**: every valid program of these rows runs, with the warning of the
  accepted point where one applies.
- **Single-row `SELECT INTO` does not change** (P3): with CHECKSINGLETON or ANSI92ENTRY and more than one
  row it is still refused, as the pages do not say what the host variables get then; Pro*COBOL `SELECT INTO`
  tables keeps `SELECT_ERROR=NO`, 1403 and SQLERRD(3) unchanged.
- **`WITH ... SELECT ... INTO` host tables is a `SELECT`** for this rule: the lowering takes it
  (`withSelectStatement`) and its rows reach `several_rows`; the guard `open_esql_select` takes the first
  word `SELECT` or `WITH`, or `SELECT` or `WITH` after `FOR :n` (as USQ-151 and USQ-154 require), in the
  answers path and Java (`openEsqlSelect`), and ODBC `done` accepts `WITH` after `without_for`, so one
  program has one answer in every path. Other statements with INTO tables (FETCH, which calls
  `several_rows` too) stay outside the guard.

## Refusals

- `USQ086` at the default and at `measured`, at the statement: `selected_into_tables` and `several_rows`
  with the place text of "Data and states", before any host variable gets a value. At `unguaranteed` it is
  accepted with the notice of the registry.
- A retired setting: `USQ085=...` or `unspecified.sql.openesql-select-into-tables-more-rows=...`, in
  `cobaltite.toml` (`[unspecified] rules`) or `--unspecified`, ends before the run with
  `USQ085 is no longer a point, so remove this setting: <reason>` or, for the old name,
  `unspecified.sql.openesql-select-into-tables-more-rows is no longer a point, so remove this setting:
  <reason>`.
- Kept: single-row `SELECT INTO` with CHECKSINGLETON (-811) or ANSI92ENTRY (-1) without `sqlcode` in the
  answer; Pro*COBOL `needs `sqlcode`` at fewer rows without it and the harness error at more rows without
  `SELECT_ERROR=NO`; `USQ084` at a cut with another warning through ODBC; `USQ089` for FETCH into tables;
  `USQ103` for FOR of 0 or less at the default.
- Nothing runs before a refusal: within the statement no host variable is written; the earlier statements
  of the program have run, and through ODBC the driver has executed the SELECT and fetched its rows, as
  the row count is needed to know whether it is `USQ085` or `USQ086`.

## What changes for programs (Affected)

- **A project or command line which sets `USQ085` or its old name stops before the run** with the
  retired-point message (`USQ085 is no longer a point, ...` or `unspecified.sql.openesql-select-into-tables-more-rows
  is no longer a point, ...`); remove the setting. Today the setting is accepted (the point had no value; it
  was refused only where it was reached). The guide tells this with an example to copy.
- `SELECT INTO` host tables with more rows than its elements runs (with +1, 21000, SQLWARN4, SQLERRD(3) n at
  the default; -811, 0 or -1 with the directives), where today answers of a description end with the harness
  error and ODBC refuses `USQ085`.
- `SELECT INTO` host tables with fewer rows (at least 1): at the default it stops with the refusal of
  `USQ086` (answers: no longer with "needs `sqlcode`"; ODBC: the text of the point changes from "no value"
  to the choice offered); with `--unspecified USQ086=unguaranteed` it runs with 0, 00000 and SQLERRD(3) the
  rows given, where today it stopped; with an answer that tells `sqlcode` it runs as today.
- No program which ran to completion today gives another output, except the retired-setting case above.

## Tests

Answers path (`run` and Java, `crates/cobaltite-interp/tests/sql/cases.rs`):

- `select_into_host_tables_open_esql_ahi1742952516498`: default more rows (4 into 3; 30 into 25), n rows,
  0 rows, table of one element (0, 1, 2 rows), `FOR m < n` and `FOR` larger than the tables, `SELECT ... WHERE`
  with no row, `WITH ... SELECT ... INTO` with 4 and with 2 rows into 3; DISPLAY of SQLCODE, SQLSTATE,
  SQLWARN0, SQLWARN4, SQLERRD(3) and the elements; an answer which tells `sqlcode` with more rows; an
  answer without `sqlcode` with `sqlstate`, `sqlwarn`, `row-count` and `message`, whose fields the fresh ending
  replaces for more rows and keeps for n rows; cuts in the answers path as today.
- `select_into_host_tables_directives_hrdbrhsqlo0b_hrdbrhsqlo05`: CHECKSINGLETON (-811, 21000, W, n),
  NOCHECKSINGLETON (0, 00000, space, n), ANSI92ENTRY (-1, 21000, W, n), ANSI92ENTRY with NOCHECKSINGLETON
  (0, 00000, space), CHECKSINGLETON with ANSI92ENTRY (-811, 21000, W) on 4 rows into 3 and 30 into 25.
- `select_into_host_tables_fewer_rows_usq086`: 1 to n-1 rows without `sqlcode` at the default (refused at
  the place with the point; output before the statement only), at `USQ086=unguaranteed` (0, 00000, space,
  SQLERRD(3) given, tables hold those rows and the later elements keep what they had), at
  `USQ086=measured` (refused); 0 rows (100, 02000, 0); n rows (0, 00000, space, n); an answer with
  `sqlcode = 0` and 2 rows (runs at the default as today); an answer without `sqlcode` with `sqlstate`,
  `sqlwarn`, `row-count` and `message`: the fresh ending replaces them at `unguaranteed`.
- `select_into_host_tables_of_pro_cobol_unchanged_7_6`: Pro*COBOL tables: more rows without
  `SELECT_ERROR=NO` (harness error), with `SELECT_ERROR=NO` and `ORDER BY` (first n, 0, SQLERRD(3) n),
  fewer rows without `sqlcode` (`needs `sqlcode``) and with it (runs); OpenESQL `FETCH` into tables with 4
  rows into 3 keeps the answer harness error `has 4 rows, but this statement gets 3` (the `FETCH` statement is not under the guard of `SELECT`/`WITH`).
- `host_tables_through_odbc_hrdbrhesql0k` (updated): through ODBC with PostgreSQL: default more rows
  (4 into 3; 30 into 25 keeps 25 and SQLERRD(3) 25), n rows, 0 rows, table of one element, `FOR m < n`,
  `FOR` larger than the tables, the three directives with 4 into 3 and 30 into 25, fewer rows (2 of 3) at the
  default and at `unguaranteed`, cut with more rows (USQ084), `WITH ... SELECT ... INTO` with 4 into 3 and 2
  into 3.
- `examples_of_host_tables_of_the_guide_ahi1742952516498`: the COBOL and TOML example blocks of
  `docs/using/input/openesql.md`, zh and ja, are equal and run (default more rows and `USQ086=unguaranteed`).

Other ways and places:

- compiled programs: `sql-host-tables-mf` and `sql-host-tables-fewer-usq086-mf` in
  `apps/cobaltite-cli/tests/compile` (the `.cbl`, `.toml`, `.args` and `.shows` files; the second with
  `--unspecified USQ086=unguaranteed`), run by `compiled_programs_do_what_run_does`; compiled programs
  share `cobaltite-description`, and ODBC has no compiled path.
- registry and policy: `unspecified_sql.rs` (`sql_points_and_their_scopes`: 105 points, MF without
  `USQ085`, `USQ085` retired with `ahi1742952516498`; `sql_points_are_refused_at_every_level`: `USQ086`
  takes `0-00000` at `unguaranteed` and is refused at `measured`; `openesql_cuts_and_host_tables_through_odbc_iaf...`:
  `USQ085` out of the loop, `USQ086` accepted at `unguaranteed`), `unspecified.rs`
  (`old_names_of_retired_points_are_told`: 8 old names, `USQ085` and its long name refused by
  `Policy::take`), `policy_of_file.rs::retired_usq085_setting_is_refused` (project `cobaltite.toml` and
  `--unspecified`, both the code and the long name).
- check, lint and graph: they do not read the points or the ending of a statement; their output for these
  programs does not change. `select_into_host_tables_in_check_lint_and_graph_ahi1742952516498` in
  `apps/cobaltite-cli/tests/graph.rs` runs `check`, `lint` and `analyze` on a program with the statement
  and checks that check and lint show nothing and that the graph has the tables written and the SQLCA.
- registry file and generated Java: `COBALTITE_WRITE_UNSPECIFIED=1` is run with
  `crates/cobaltite-java/tests/unspecified.rs` after `sql.toml` changes; `Unspecified.java` is committed.

## Docs which change with the code

- `docs/using/input/openesql.md`, zh and ja:
  - The bullet "Host tables of INSERT, ... SELECT INTO ..." (en 563-567, zh 555-559, ja 555-559):
    SELECT INTO into tables with more rows (the table of directives and SQLERRD(3)), with fewer rows (the
    point `USQ086`, `unguaranteed` 0 and 00000, an answer which tells `sqlcode`), 0 rows 100, `WITH ...
    SELECT ... INTO`, the retired `USQ085` setting with its message; a guide example (COBOL and the answer
    TOML) to copy, run by `examples_of_host_tables_of_the_guide_ahi1742952516498`; the points list removes
    `USQ085`/`USQ086` from the refused points.
  - Narrow the two paragraphs which say a `SELECT ... INTO` with CHECKSINGLETON or ANSI92ENTRY and more than
    one row is refused to **single-row** SELECT INTO (host tables follow USQ-151/USQ-152): "Where OpenESQL
    differs from Db2" en 370-373 (zh 369, ja 369) and "SELECT INTO" through ODBC en 601 (zh 593, ja 593).
    Without "single-row" both would be false for host tables after this change.
- `docs/unspecified-behaviour.md`, zh and ja: the table loses the `USQ085` row and shows `USQ086` as
  `refuse, unguaranteed`; the summary paragraph (line 1231) and the `USQ081` to `USQ088` section; the
  retired list names `USQ085`. `docs/unspecified-inventory.tsv`: `USQ085` retired, `USQ086` with its value.
- `docs/dialects/compatibility/README.md`, zh and ja: footnote 19 of OpenESQL, the list of points of host
  tables (`USQ085` retired, `USQ086` with a value).
- `docs/evidence/README.md` and `docs/evidence/sql.md`: the joining reading of `USQ085` and the search of
  `USQ086`, with the web records of 2026-12-25, 2026-12-30 and 2026-12-31 (headless Firefox; Bing and
  Yahoo! JAPAN, English, Japanese and Chinese; Google timed out, DuckDuckGo gave a challenge; English
  only, the copies of evidence in zh and ja are not changed).
- `design/cases/openesql-host-tables.tsv`: the rows `USQ-151` to `USQ-155` get their tests and state `ok` /
  `refused` with the code.

## Known limits

- `DIALECT=MAINFRAME` of the directive table (ED 11.0/12.0 en `ahi1742952516498`, ED 11.0 ja
  `HRDBRHESQL0T`) is not reached: the option is refused at lowering in every dialect.
- Java has no ODBC; compiled programs have no ODBC driver.
- Driver prefetch is not assumed: `selected_into_tables` fetches one row more than `n` and closes the
  statement, as today.

## Neighbours

- The calls of stored procedures in `to_odbc.rs` (`called_procedure`) and the SQLDA changes in `sql.rs`
  (`in_sqlda`) share no line with `several_rows`, the table branch of `answered` or `selected_into_tables`;
  when those changes meet this one, the functions named here keep their names and the tests their names.
- Changed later by `design/procobol-descriptor-points.md`: `sqlda_put_name_bytes` (the cut and USQ160, USQ030 retired) and `ansi_describe` (now also USQ161). Not touched: `fetched_into_tables` (USQ089), USQ038, USQ112 and USQ053.
