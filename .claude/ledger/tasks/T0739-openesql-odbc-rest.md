---
id: T0739
title: OpenESQL through ODBC - WHERE CURRENT OF and CALL in dynamic SQL, DESCRIBE CURSOR, other FETCH forms, BEHAVIOR=UNOPTIMIZED, SQLCODE for a missing table
short: ODBC 其余写法
state: running
priority: high
owner: internal-designer
worktree: /home/demo/Workspaces/koopa-rs-t0739-describe
branch: t0739-describe
claims: [to_odbc.rs, odbc.rs, odbc/driver.rs, DESCRIBE in ir/src/sql.rs]
batch: 298
size: M
estimate_h: 4
actual_min: 0
progress: 10
depends: [T0685]
---

## Brief

Refusals of valid code: `to_odbc.rs` 1799, `openesql.md` 467 (check first which of the list still hold), `done/T0539-*.md` line 58, `done/T0512-*.md` line 58, and USQ113 for a missing table in SQL Server and Db2 (`done/T0616-*.md` line 144).

## Cases (before the code)

Pages of Visual COBOL 12.0 unless told. "ODBC": run and compiled, as Java has no OpenESQL through ODBC (T0514). "answers": all three ways.

| No | Input | Expected | Page |
|---|---|---|---|
| A1 | EXECUTE IMMEDIATE, and PREPARE and EXECUTE, of UPDATE or DELETE WHERE CURRENT OF an open cursor, ODBC | goes to the driver as written, at the current connection; SQLERRD(3) as the static one | bmh1742952517431, fut1742952514698 |
| A2 | the same, no such cursor at the server | the error of the driver, -10000 | the same; hqm1742952528237 |
| A3 | the same, a cursor of the program open and declared in lower case with NOCURSORCASE | refused at EXECUTE, as the static one: no page tells its name of ODBC | bmh1742952517431 |
| B1 | PREPARE '{call P(?, ? out)}', EXECUTE USING :A, :B | runs; :B gets the value; an OUT item is not read before | dbdyna (NX 3.1 to 5.1, SE 2.0 to 5.1), BKDBDBDYNAS015 (ED 2.3) |
| B2 | IN, INPUT, OUT, OUTPUT, INOUT after a marker | as after a host variable | the same |
| B3 | FOR :N EXECUTE S USING tables | once for each row, OUT into the elements | the same |
| B4 | EXECUTE IMMEDIATE '{call P()}' | runs | ezh1742952515167 |
| B5 | CALL without braces, PREPARE and EXECUTE IMMEDIATE | refused: "must be enclosed in braces" | dbdyna |
| B6 | a marker with CURSOR | refused: a result set of Oracle as a parameter | dbdyna, iaq1742951816041 |
| B7 | a cursor of a prepared call, OPEN USING, FETCH to 100, CLOSE | rows; OUT parameters at CLOSE, as the static one | dbdyna, HRDBRHESQL0L |
| B8 | B7 declared SCROLL ... FOR READ ONLY | as B7: the example of the page has it, and the result set is "forward only read only"; KEYSET and the like stay refused | dbdyna, yiw1742952217328 |
| B9 | a prepared call which gives a result set to EXECUTE; markers and USING not equal; DESCRIBE of a prepared call | USQ112; USQ064 refused at every level for a call; refused, not yet | yiw1742952217328 |
| C1 | DESCRIBE CURSOR of an open cursor, static or prepared, ODBC | the SQLDA as DESCRIBE of the statement has it, USQ074 and USQ075 too | elf1742952514882 |
| C2 | the same with the answers of a description | `columns` of the answer of its query | the same |
| C3 | the cursor is not open, both ways | refused: "The name of an open cursor", and no SQLCODE for another | elf1742952514882 |
| C4 | DESCRIBE CURSOR with another precompiler | refused as before | - |
| D1 | FETCH ABSOLUTE, RELATIVE, CURRENT, BEFORE, AFTER | stays refused: not on the page | wyi1742952484157 |
| D2 | FETCH PREVIOUS | stays USQ046 | wyi1742952484157 |
| E1 | UNOPTIMIZED, a cursor neither FOR UPDATE nor FOR READ ONLY, or FOR UPDATE, no scroll option | DYNAMIC, or FORWARD where the driver has no DYNAMIC; LOCKCC, or READONLY where it has no LOCKCC for that type | uqa1742952474083, xoy1742952517047, lao1742952516598 |
| E2 | E1 with ESQLVERSION=2.0 | KEYSET and OPTCC | the same |
| E3 | UNOPTIMIZED, FOR READ ONLY | forward and read only, as before | GUID-643BE97C (ED 2.3) |
| E4 | UNOPTIMIZED, a scroll option in DECLARE CURSOR | that type, the concurrency of E1 | vrs1742952484075 |
| E5 | FETCH PRIOR where E1 gives FORWARD (psqlODBC) | the error of the driver | xoy1742952517047 |
| E6 | SET SCROLLOPTION, SET CONCURRENCY through ODBC | stays refused: they change the cursors declared after them at run time | xoy1742952517047, lao1742952516598 |
| F | a missing table with SQL Server and Db2 (42S02) for USQ113 | done already: the error of the statement; unit test only | hqm1742952528237 |

## Time
- 2026-12-30 00:05 → 00:22 internal-designer (slice C; T1153 in the same session)
- 2026-12-29 12:04 → 12:24 docs-writer (shared with T0970: only the case table)

## Log
- 2026-12-30 internal-designer: slice C designed: design/openesql-describe-cursor.md, design/cases/openesql-describe-cursor.tsv (ODC-001 to 035, 050 to 067), first commit of t0739-describe. No cargo run; design_cases rules checked by hand and precheck text.
- 2026-12-30 PM: this task is slice C (DESCRIBE CURSOR); design next. Shares execSQL files with T0913: coded on the joined tree after it. Two PostgreSQL trials named in studies/T0739.md belong to its unit tests.
- 2026-12-29 PM: decisions on studies/T0739.md: slices C, A, B, E in this order; DISCONNECT first as T1153; compiled programs through ODBC are T1154, until then "not yet" and told; E alone, with FOR UPDATE a point after a web search; A at a closed cursor or another connection as in static SQL; FETCH ABSOLUTE with answers stays.

- 2026-12-29 12:24 docs-writer: case table written; no code, as no new task starts before written work is on main (PM). The worktree has only the T0970 patch.
- Noticed, note only: through ODBC a parameter "? CURSOR" would go to the driver as an input marker with the word behind it (`odbc::call_of`); B6 refuses it.
- 2026-12-26 18:40 pm: created from the pass of T0724.

## Result
