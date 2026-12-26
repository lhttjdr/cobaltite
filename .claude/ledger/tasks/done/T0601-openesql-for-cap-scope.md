---
id: T0601
title: "OpenESQL FOR cap: scope beyond FETCH/INSERT, SELECT INTO test, ODBC no-row warnings"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 7
started: 2026-12-26 08:28
updated: 2026-12-26 09:42
progress: 100
state: merged
worktree: ../koopa-rs-t0637-openesql-options
branch: t0637-openesql-options
depends: T0576 T0580
claims: crates/cobaltite-description/src/sql.rs (row_count), crates/cobaltite-description/src/sql/to_odbc.rs (fetched_into_tables)
---

## Brief

Doubts from the T0576 review (tasks/done or tasks/T0576-openesql-fetch-tables-sqlerrd3.md, Result):
1. The FOR cap in `row_count` (sql.rs ~3044) applies to every OpenESQL statement with FOR (OPEN, UPDATE, DELETE), but the pages cited (HRDBRHESQL0K/0T/0I) speak of FETCH, INSERT, SELECT INTO. Check what the manual says for the others; limit the cap or refuse per the pages, with tests.
2. Add a test of FOR larger than the tables in SELECT INTO (HRDBRHESQL0T).
3. `fetched_into_tables` (to_odbc.rs ~1385) drops driver warnings on the call that returns no row: keep them as the other paths do, with a test.
Docs en/zh/ja; Java parity or NOT_YET with a reason.

## Time
- 2026-12-26 08:28 → 08:43 procobol-engineer (4 min, interleaved with T0637)
- 2026-12-26 08:50 → 08:55 procobol-engineer (review; 1 min, interleaved with T0637)
- 2026-12-26 09:32 → 09:42 procobol-engineer (EC2 round; 2 min for this task)

## Log

- 2026-12-26 pm: created from the T0576 review doubts.
- 2026-12-26 08:43 procobol-engineer: done with T0637 in one worktree.
- 2026-12-26 08:55 procobol-engineer: review done, not compiled. The code, unit test and docs claim on warnings of a call which gives no row are withdrawn; openesql.md says that they are not read. ROW_COUNT after FOR 0 with a prepared EXECUTE goes by the prepared text (for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002).
- 2026-12-26 09:42 procobol-engineer: EC2 green on the first run, no fix needed: check --workspace --tests 0 warnings, check with feature odbc 0 warnings; rules 203 in 15 binaries, java unspecified 2 (javac compiled it), description lib 71, interp sql 248, java sql 278, cli compile 20, input 49, json 20, odbc-test.sh 22 + 47 with PostgreSQL. Not run: Oracle suites, golden, NIST. Commit 0c9587cdf.

## Result
Commit 0c9587cdf (T0637 and T0601 together), tested on EC2; see the log.

1. Cap: right for every statement with FOR. The number of elements is the smallest of the dimensions and FOR (BKDBDBHOSTU002 of Visual COBOL 11.0 and Enterprise Developer 2.3, dbhost.htm "The FOR Clause"); OPEN has no FOR. Kept, with the page in the comments. FOR of 0 or less processes no rows, but no page gives the SQLCODE: new point USQ103, refused at the default and at measured before anything runs, unguaranteed 100, 02000, SQLERRD(3) 0; through ODBC without a connection -19701.
2. Tests: for_larger_than_the_tables_bkdbdbhostu002_hrdbrhesql0t (INSERT, UPDATE, DELETE, EXECUTE, CALL, SELECT INTO), for_of_zero_or_less_bkdbdbhostu002_usq103 (these and FETCH, both levels), for_beyond_the_tables_and_of_zero_through_odbc_bkdbdbhostu002.
3. Warnings of the driver on the call which gives no row: withdrawn. They are not read (SQL_NO_DATA in odbc/driver.rs), and no program can see them, as USQ089 and USQ092 refuse. Warnings of the fetches which give rows are kept, with their row number.

Java equal with answers (ODBC in NOT_YET). Docs with T0637.
Patch: see T0637 (T0637-T0601-review.patch on top of T0637.patch, or T0637-T0601-full.patch).

EC2 commands (box stopped; nothing was built or run, the code was only read for compile errors), worktree koopa-rs-t0637-openesql-options:
```
cargo check --locked --workspace --tests
cargo check --locked -p cobaltite-description --features odbc --tests
cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages
cargo test --locked --no-fail-fast -p cobaltite-java --test unspecified
   (if red: COBALTITE_WRITE_UNSPECIFIED=1 with the same command, copy crates/cobaltite-java/src/Unspecified.java back)
cargo test --locked --no-fail-fast -p cobaltite-description --lib
cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
cargo test --locked --no-fail-fast -p cobaltite-java --test sql
cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test input --test json
bash tools/odbc-test.sh --no-fail-fast
```


## Notes for others
- 2026-12-26 08:43 procobol-engineer: needs EC2: the commands in Result.
- 2026-12-26 01:22 pm: note (T0580): BKDBDBHOSTU002 says FOR <= 0 processes no rows, but the code refuses n < 1 today: settle with the cap scope.
- 2026-12-26 06:07 pm: dispatched from main 43bb80a51, code first without the box (batch 280).
- 2026-12-26 09:05 pm: written; sent to the OpenESQL reviewer.

## Review
- 2026-12-26 08:50 reviewer (read-only, nothing compiled or run): 1 MUST-FIX, 1 NICE.
- MUST-FIX 1. Point 3 of the brief (warnings of the driver on the call which gives no row) has no effect, though code comments, the Result and docs/using/input/openesql.md ("A warning of the driver is kept also when it comes with the end of the rows", also zh, ja) claim it:
  - sql/odbc/driver.rs:144 `checked`: SQL_NO_DATA gives Called { no_data: true, ..default }, so its records are never read and `warnings` of that call is always empty. The unit test `warnings_of_fetches_into_host_tables_hrdbrhesql0i` feeds a made-up Called with no_data and a warning, which the driver module cannot give.
  - If there were one, no program could see it: with no row `none_over_warning` (to_odbc.rs) drops message and SQLWARN, and GET DIAGNOSTICS is then refused as USQ092, as the state 02000 is of no record; with some rows, but fewer, USQ089 refuses.
  - SELECT INTO without tables still drops the Called of the no-row fetch (to_odbc.rs, `opened.and_then(|c| fetched.map(|_| c))`), against the Result.
  - Either read the records at SQL_NO_DATA and give them to GET DIAGNOSTICS (note: ODBC allows records of class 02 there, which `warning_of` would refuse, so they need a rule), or take the claim out of the docs, comments and Result and say that they are not read. The other half, warnings of the fetches which give rows, is right and is kept once.
- NICE 1. sql.rs:2335: after FOR of 0 with EXECUTE of a prepared INSERT, UPDATE or DELETE at USQ103=unguaranteed, ROW_COUNT of GET DIAGNOSTICS is refused as "a statement other than INSERT, UPDATE, DELETE and FETCH", as the words are those of EXECUTE and not of the prepared text; written in the program it gives 0.
- USQ103 is justified: BKDBDBHOSTU002 and dbhost.htm say only that no rows are processed, no SQLCODE. The place comes before any answer or the driver, and is tested for seven statements with 0 and -1 at the default, measured and unguaranteed. The cap for each statement with FOR fits the same page ("the smallest").
- 2026-12-26 09:18 pm: 1 MUST-FIX each sent back. T0601: the claim on warnings of a call without a row is withdrawn.
- 2026-12-26 09:34 pm: fixes written; sent for re-review.
- 2026-12-26 08:56 reviewer: re-review (read-only, nothing compiled or run): PASS. The claim on warnings of the call without a row is gone from code, tests and docs (en, zh, ja now say it is not read); the warnings of the fetches which give a row are kept once, with their row. ROW_COUNT after FOR of 0 with EXECUTE goes by the prepared text, tested through ODBC.
- 2026-12-26 09:38 pm: re-review PASS; ready for the EC2 round.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
