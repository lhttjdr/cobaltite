---
id: T0624
title: "OpenESQL through ODBC: execute SET OPTION (LOGINTIME before CONNECT), SET :h = CURRENT CONNECTION/DATABASE, GET DIAGNOSTICS, SET TRACELEVEL, GET HENV, BIND CONNECTION"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1
actual_min: 37
progress: 100
started: 2026-12-26 03:35
updated: 2026-12-26 04:32
state: merged
worktree: ../koopa-rs-t0624-openesql-options
branch: t0624-openesql-options
commits: aea3f922f
depends: T0577
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), docs/using/input/openesql.md
---

## Brief

T0577 (tasks/T0577-openesql-call-no-connection.md) made these valid OpenESQL statements an honest "not yet". Implement those whose pages say enough (dvh1742952516867 for SET host_variable; the SET OPTION page has LOGINTIME before CONNECT as its example); refuse the rest with the page. ODBC tests via odbc-test.sh; Java equal or "not yet"; docs en/zh/ja; compatibility table.

## Time
- 2026-12-26 04:19 → 2026-12-26 04:32 runtime-engineer (10 min; share of one EC2 session of 13 min)
- 2026-12-26 04:02 → 2026-12-26 04:08 runtime-engineer (6 min, review fixes)
- 2026-12-26 03:35 → 2026-12-26 03:56 runtime-engineer (21 min)

## Log
- 2026-12-26 04:32 runtime-engineer: EC2: both tasks: check without warnings, also with the feature odbc; rules 3+21+20, description 67, semantics ids 1, interp lib 2, micro_focus 189 (4 ignored), sql 234, java sql 263 and unspecified 2, cli compile 20, input 49, json 20, unspecified 11, through ODBC with PostgreSQL 20 (description) and 44 (interp sql), all passed, none skipped. QUERYTIME 1 ends pg_sleep(4) with -10000. Golden and NIST not run. Nothing had to be fixed. Commit aea3f922f.

- 2026-12-26 04:08 runtime-engineer: the 5 MUST-FIX and the 3 decisions of the review are done (list under "Result"); not compiled, not committed; both patches refreshed.
- 2026-12-26 02:58 pm: created from the T0577 review.
- 2026-12-26 03:56 runtime-engineer: written on top of T0545 in the same worktree (code, tests, registry USQ091 and USQ092, inventory, Unspecified.java, Java NOT_YET, docs en/zh/ja, compatibility); diff read against testing.md; NOT compiled, not committed (box off). Progress 90 is an estimate: all written, compile and tests left. Patch of both tasks: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0624/T0545-T0624-openesql-options.patch (T0545 alone: T0545-openesql-scroll-option-choice.patch beside it).
- 2026-12-26 03:56 runtime-engineer: search for USQ091 and USQ092 recorded in docs/evidence/sql.md: local pages of all versions; web: Yahoo! JAPAN only the known pages, Bing unrelated, Google 429, DuckDuckGo a challenge. No page settles them.

## Result
Committed as aea3f922f in t0624-openesql-options (on 6a8986354) and tested on EC2: both tasks: check without warnings, also with the feature odbc; rules 3+21+20, description 67, semantics ids 1, interp lib 2, micro_focus 189 (4 ignored), sql 234, java sql 263 and unspecified 2, cli compile 20, input 49, json 20, unspecified 11, through ODBC with PostgreSQL 20 (description) and 44 (interp sql), all passed, none skipped. QUERYTIME 1 ends pg_sleep(4) with -10000. Golden and NIST not run. The notes below on "uncommitted", "not compiled" and "tests left" are from before.
Uncommitted in koopa-rs-t0624-openesql-options, on main 6a8986354, together with T0545.
- Runs, with a connection or without: SET OPTION LOGINTIME and QUERYTIME (for each CONNECT, and each statement, after it), SET :h = CURRENT CONNECTION and CURRENT DATABASE, SET TRACELEVEL (no trace written, as with the directive), GET DIAGNOSTICS (ROW_COUNT, NUMBER, SQLCODE, SQLSTATE, MESSAGE_TEXT; leaves the SQLCA).
- Refused with the page: GET HENV, BIND CONNECTION. Not yet: SET OPTION DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP, DETECTDATE, APPLICATION, HOST; ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS.
- Points: USQ091 and USQ092 without a value, with the reason in sql.toml and unspecified-behaviour.md; USQ094 (MESSAGE_TEXT after a statement which ended well) takes spaces at unguaranteed. Registry 355 points (USQ 65), inventory 578 rows (USQ093 is T0561's and not in these counts).
- cobaltite-native: the arm of cbl_sql_ended for an outcome which is not known is an internal error, with a comment why no program reaches it.
- LOGINTIME: 10 s at each CONNECT without SET OPTION, as the page has it; a driver which does not take the default goes on (unit test). The page has GET DIAGNOSTICS for Windows only, here it runs on each platform.
- A driver which does not take a time that the program set is an error of the environment, without "not supported" and without a code (OdbcError::Environment). That, and a record of class IM, psqlODBC cannot reach: unit tests only.
- ERRORMAP maps each record of the driver (rzl1742952189757). An error of OpenESQL itself stays USQ092, also with ERRORMAP.
- WHENEVER after GET DIAGNOSTICS is refused only for the condition which the statement before it met.
- SET TRACELEVEL 1 to 6: one warning at the end of the run, in cobaltite run, run --json (new id run.sql.not-done, kind not-done) and compiled programs.

Tests left (EC2), T0545 included:
- cargo check --locked --workspace --tests
- cargo check --locked -p cobaltite-description --features odbc --tests
- cargo test --locked --no-fail-fast -p cobaltite-rules --test unspecified --test unspecified_sql --test manual_pages
- cargo test --locked --no-fail-fast -p cobaltite-description --lib
- cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
- bash tools/odbc-test.sh --no-fail-fast (all of through_odbc, and the driver unit tests)
- cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified
- cargo test --locked --no-fail-fast -p cobaltite-semantics --lib ids
- cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test input --test json (new: compile/sql-tracelevel-mf, traces_of_openesql_are_a_warning_of_run)

Look at first there: whether pg_sleep(4) ends at QUERYTIME 1 with psqlODBC (-10000); how SET :NAME :I = ... and GET DIAGNOSTICS without items are lowered; that a FETCH without a row gives ROW_COUNT 0.

## Notes for others
- 2026-12-26 03:06 pm: from the T0577 re-review: move the doc comment of prepared() back (cobaltite-description/src/sql.rs:2982-2988, unconnected() was inserted under it); SET :NAME :IND = CURRENT CONNECTION is not matched (the page has no indicator).
- 2026-12-26 03:28 pm: dispatched (t0624-openesql-options), code first without the box; estimate 1 h.
- 2026-12-26 03:56 runtime-engineer: for the PM, possible tasks: the options of SET OPTION which are not done; ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS. docs/unspecified-inventory.tsv has no rows for USQ081 to USQ090 (from before this task).
- 2026-12-26 03:56 pm: review dispatched.

## Review
- 2026-12-26 04:01 reviewer (from 03:57, read-only, not compiled): **MUST-FIX** 1-5.
  1. ERRORMAP with GET DIAGNOSTICS is settled, but refused as USQ092: crates/cobaltite-description/src/sql/to_odbc.rs:654, test comment cases.rs:9006 ("no page says"), docs/unspecified-behaviour.md en/zh/ja. SQL Error Mapping (rzl1742952189757 of VC 12.0): "also applies to GET DIAGNOSTICS statements, using the data in RETURNED_SQLCODE, RETURNED_SQLSTATE, and MESSAGE_TEXT", and ~ sets the host variable of MESSAGE_TEXT to spaces; the GET DIAGNOSTICS page itself points there. Apply the map to each record as `map_errors` does for the SQLCA, with a test; name the page in `searched` of USQ092.
  2. WHENEVER after GET DIAGNOSTICS ends runs whose result is not open: to_odbc.rs:760 sets `unknown` for any outcome, and `ended_if_known` (sql.rs:517) then fails for every condition. Example: WHENEVER NOT FOUND GO TO X in force, SQLERROR CONTINUE, a DELETE fails with -10000, GET DIAGNOSTICS: whether WHENEVER acts again or not, NOT FOUND does not fire, yet the run is refused. Refuse only where the asked condition is the kept outcome; test both cases.
  3. Native, crates/cobaltite-native/src/sql.rs:285: no existing test covers the new Err arm (compile/sql-ibm.cbl has WHENEVER with a known outcome only; the native crate has no SQL tests, so "cargo test -p cobaltite-native sql" runs none). By reading, no compiled program reaches it: the crate has no `odbc` feature, without a connection no GET DIAGNOSTICS succeeds while an outcome is kept, and native never makes a text known in part. So make it an internal error with a comment saying this (testing.md), or revert it; if a program does reach it, add the test in apps/cobaltite-cli/tests/compile.rs.
  4. BIND CONNECTION gives the wrong reason: to_odbc.rs:567 and :1885, cases.rs:8937, openesql.md en/zh/ja. The ADO.NET page (VC 12.0) draws EXEC ADO ... WITH TRANSACTION. The EXEC SQL form is that of Enterprise Developer 12.0, same page id: "Enables a JDBC connection object to be shared with OpenESQL". Say JDBC and cite Enterprise Developer.
  5. No reason is given why no level accepts USQ091 and USQ092 (docs only: "no choice", "No value, so every level refuses it"). `unguaranteed` needs no source, so say why no choice is offered. USQ092 bundles several questions under one code; MESSAGE_TEXT after a statement which ended well refuses the example loop of the page itself (it reads MESSAGE_TEXT of every record). Give that one a code of its own with an `unguaranteed` value (e.g. spaces), or write down why not.
- Checked and in order:
  - LOGINTIME, QUERYTIME, CURRENT CONNECTION/DATABASE (NONE without a connection), ROW_COUNT, NUMBER, the CONDITION items, SQLCA untouched: as the pages say. GET HENV refused with its page.
  - USQ091 and USQ092 (but for ERRORMAP) are open on the pages read; places tested at the default and at a non-default level.
  - "Not yet": SET OPTION APPLICATION, HOST, DATE, DETECTDATE and ROW_NUMBER, COLUMN_NUMBER are tested by programs; TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP and DB2_ROW_NUMBER share those arms. They are refused at the statement, before it does anything; what ran before stays, as with the other ODBC refusals.
  - Java NOT_YET has the 4 new tests; registry 64 USQ / 354, inventory 577, Unspecified.java, docs en/zh/ja and compatibility agree. No compile error found by reading (odbc-sys is not on this machine, so its LOGIN_TIMEOUT and QueryTimeout names are unchecked).
- The two refusals with unit tests only: accepted. Other drivers can reach them, so they are real refusals, not internal errors. The unit tests pin the text (`not_taken`, `code_of`), not the branch in `taken_as_asked`.
- For the PM, not blocking:
  - SET TRACELEVEL 1-6 is silent at run time: only the docs say that no trace is written, as for the directive. A warning would be better.
  - The page gives LOGINTIME a default of 10 s; it is not set, only documented. The page settles it, so it should become a task or be set.
  - "a driver which does not take the option" is refused because the page is silent, but has no registered point (nor has the like refusal of scroll options, T0539).
  - docs/zh/using/input/openesql.md: the link to unspecified-behaviour.md lacks the anchor which en has.
- 2026-12-26 04:02 pm: 5 MUST-FIX sent back with decisions: LOGINTIME default 10 s is set, TRACELEVEL warns, no code for an option the driver does not take, USQ094 for the page's example loop.
- 2026-12-26 04:09 pm: re-review dispatched. Extra files accepted (cli run.rs, semantics ids.rs, interp, native, docs/using/json.md). Totals expected at the merge of batch 279, to be counted, not trusted: 351 + T0596 2 + T0607 6 + T0604 3 + T0545/T0624 4 + T0575/T0561 2 = 368 points.
- 2026-12-26 04:10 reviewer (re-review from 04:09, read-only, not compiled): **PASS**, once the EC2 tests are green. The same worktree has one MUST-FIX of T0545 (a test, see its Review).
  - 1 ERRORMAP: each record of the driver goes through `map_errors`; ~ gives spaces; test with a new message, ~ and no message. Errors of OpenESQL itself stay USQ092.
  - 2 WHENEVER: `odbc_kept` counts only for the condition met; unit test, and programs for both cases.
  - 3 Native: internal error with the reason. 4 BIND CONNECTION: JDBC, Enterprise Developer 12.0, in the message and docs.
  - 5 Reasons for USQ091 and USQ092 in sql.toml and docs en/zh/ja. USQ094 runs the page's loop: default and `measured` refuse, `unguaranteed` gives spaces and the notice.
  - LOGINTIME: 10 s set at each CONNECT; a driver which refuses the default goes on, one which refuses a time the program set ends the run (`OdbcError::Environment`, all matches have the arm). Decision by `login_time_set`, unit-tested.
  - `run.sql.not-done`: fits the scheme. ID in ids.rs and the json.md tables of all three languages, kind `not-done` beside `assumed` and `unused`, severity warning, position null, by the existing `Sink::warning`; JSON version and exit code unchanged. No duplicate: `unspecified` needs a point code, `unused` is info about the description. Cleared at the start of a run unit; told after a failed run too, like the points.
  - Tested in run and compiled (compile/sql-tracelevel-mf, which compares both) and run --json (input.rs). Java is unaffected: OpenESQL through ODBC is refused there.
  - No compile error found by reading; LOGIN_TIMEOUT and QueryTimeout are in odbc-sys 0.31.3.
  - Not blocking: with `[[sql]]` answers instead of `[database]`, SET TRACELEVEL gives no warning, as before.
- 2026-12-26 04:10 pm: re-review PASS; ready for the EC2 round of batch 279.
- 2026-12-26 04:32 pm: aea3f922f verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
