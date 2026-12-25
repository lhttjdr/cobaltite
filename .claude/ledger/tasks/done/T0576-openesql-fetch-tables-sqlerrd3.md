---
id: T0576
title: "OpenESQL FETCH into host tables: SQLERRD(3) is cumulative in sql.rs answered (HRDBRHESQL0I: rows of this FETCH only); then enable FETCH into tables"
owner: runtime-engineer
priority: high
size: S
estimate_h: 3
actual_min: 36
progress: 100
state: merged
worktree: ../koopa-rs-t0576-openesql-fetch-tables
branch: t0576-openesql-fetch-tables
depends: T0512 T0559
claims: crates/cobaltite-description/src/sql.rs (answered, SQLERRD(3)), OpenESQL ODBC fetch, Java CobolSql
commits: [b6c529152]
updated: 2026-12-26 00:17
---

## Brief

From T0512 (tasks/T0512-openesql-host-tables-types.md, Result "Open"/Notes). HRDBRHESQL0I says SQLERRD(3) after a FETCH into host tables counts only the rows this FETCH got; the shared code makes it cumulative for OpenESQL with tables (answers and database). Fix at the source, then enable FETCH into tables (now refused by T0512). Research the SQLCODE of a short last batch (answers give 100, a database answer keeps 0): follow the page, or register a USQ point if none settles it. Tests naming the page; Java equal to run or refusing "not yet" before running; docs en/zh/ja (openesql.md, compatibility README).

## Time
- 2026-12-25 23:41 → 2026-12-26 00:17 runtime-engineer (36 min)
- 2026-12-26 00:20 → 2026-12-26 00:35 reviewer (15 min)

## Log

- 2026-12-25 pm: created from the T0512 report.

- 2026-12-26 00:06 runtime-engineer: evidence: FETCH HRDBRHESQL0I (VC 11.0/ED 3.0-11.0 ja, wyi1742952484157 12.0): 100 only when no more rows; SQLERRD(3) rows actually fetched; FOR = maximum. Short last batch: no page (also SE 4.0 dbembe/dbdata, ADO FETCH tjq1742952519083; web: Google 429, Bing junk/no hits, DDG challenge, Yahoo JP hits = same pages) -> USQ089 (MF, no value).
- 2026-12-26 00:06 code: sql.rs answered: OpenESQL FETCH not cumulative (answers and database); answers with fewer rows need sqlcode; rows of OPEN with fewer -> USQ089; row_count: OpenESQL FOR > tables = size (HRDBRHESQL0K/0T/0I). to_odbc.rs: FETCH NEXT into tables (fetched_into_tables), USQ089 at end of rows and after a driver error. Java CobolSql same (rowCount, cumulative, USQ089). Tests: cursors_of_open_esql rewritten (old 100 for a short batch was a guess -> USQ089), new fetch_into_host_tables_through_odbc_hrdbrhesql0i (Java NOT_YET), T0512 FETCH refusal assertion removed. Docs en/zh/ja openesql.md, unspecified-behaviour (344/USQ 60), evidence/sql.md, compatibility README. Progress 75% (code+docs done, tests running).

- 2026-12-26 00:16 tests (EC2): check workspace --tests and description+interp --features odbc 0 warnings; interp --test sql 223/223; java --test sql 252/252 (first run: javac duplicate variable got, fixed); odbc-test.sh description lib odbc 16/16, interp sql odbc 35/35 incl. fetch_into_host_tables_through_odbc_hrdbrhesql0i (first run had set_connection_through_odbc_yfj1742952516683 fail once, passed on rerun, unrelated code; flaky?); java unspecified 2/2; rules unspecified_sql 17/17, manual_pages 3/3, docs_contents 3/3. target/tmp removed. Commit b6c529152. Progress 100% (code, tests, docs).

- 2026-12-26 00:34 reviewer: review of b6c529152 (diff vs 91307ac59, read-only): PASS. USQ089 reached at all three places (OPEN rows, ODBC end of rows, ODBC driver error) at default and unguaranteed, before host variables or cursor state change (OPEN-rows check before open.at.clear; ODBC before cells); answer-path lacks sqlcode tested; SQLERRD(3) per FETCH in answer and OPEN-rows paths, Rust and Java alike (Java runs cursors_of_open_esql via include!, ODBC test NOT_YET with reason); FOR clamp tested for FETCH (description and ODBC) and INSERT (ODBC); registry 60/344 agrees with docs en/zh/ja and Unspecified.java (3 rows); no todo.md, no vendor comparison. Doubts, not must-fix: (1) the SELECT INTO FOR > tables clamp (HRDBRHESQL0T) has no test of its own; (2) fetched_into_tables drops the warnings of the call that returns no row; (3) the clamp applies to every OpenESQL statement with FOR (OPEN, UPDATE, DELETE too), not only the three pages cited.

## Result
Commit b6c529152 on t0576-openesql-fetch-tables. SQLERRD(3) of an OpenESQL FETCH into host tables is the rows of that FETCH (HRDBRHESQL0I), with answers and with a database (sql.rs answered; Java CobolSql). OpenESQL FOR larger than the tables = their size (HRDBRHESQL0K/0T/0I; row_count/rowCount). FETCH NEXT into host tables through ODBC enabled (to_odbc.rs fetched_into_tables); none is 100.
Refusals added (each reached by a program, default and USQ089=unguaranteed):
- USQ089 (new, MF, no value) from OPEN rows, fewer rows than elements -> cursors_of_open_esql (interp + Java)
- USQ089 through ODBC at end of rows, and after a driver error (UseDeclareFetch=1;Fetch=1, 22012 after 2 rows) -> fetch_into_host_tables_through_odbc_hrdbrhesql0i
- answer with fewer rows than elements and no sqlcode -> lacks sqlcode (description error, as for SELECT INTO tables) -> cursors_of_open_esql
Refusals removed: ODBC FETCH into host tables (T0512); OpenESQL FOR > tables ("there are N rows, but a table only has M"), no OpenESQL test pinned it.
Behaviour changed: a short last batch from OPEN rows was 100 (a guess, pinned in cursors_of_open_esql), now USQ089.
Search: docs/{,zh/,ja/}evidence/sql.md (USQ089 entry): local MF manuals, SE 4.0 dbembe/dbdata, web (Google 429, Bing junk/none, DDG challenge, Yahoo JP).
Docs en/zh/ja: openesql.md, unspecified-behaviour.md (344, USQ 60), evidence/sql.md, compatibility README (cell stays ◐).
Open: docs/todo.md line ~735 still lists "host tables of FETCH" among OpenESQL-through-ODBC open items; not edited (todo is being retired, T0578): PM to drop that part when mapping.

Review 2026-12-26 (reviewer): PASS, doubts in the Log.

## Notes for others
- 2026-12-25 22:13 pm: note from T0512 (tasks/T0512-…md): FOR larger than the host tables is refused by row_count in sql.rs before from_odbc runs; HRDBRHESQL0K/0T make FOR a maximum, so use the smaller of the two. Belongs here (sql.rs). New points from T0512 are USQ081–USQ088; next free after T0512 is USQ089.
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
- 2026-12-25 23:41 pm: dispatched from origin/main 91307ac59.
- 2026-12-26 00:20 pm: b6c529152 verified (clean); review dispatched. todo.md is deleted now, nothing to drop.
- 2026-12-26 00:23 pm: review PASS; ready-to-merge at b6c529152 (batch 275). Doubts -> T0601.
- 2026-12-26 00:40 pm: merged in batch 275 (main 38dfd64b1).
