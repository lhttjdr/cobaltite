---
id: T0637
title: "OpenESQL: the remaining options of SET OPTION, ROW_NUMBER and COLUMN_NUMBER of GET DIAGNOSTICS; inventory rows of USQ081 to USQ090"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 39
progress: 100
started: 2026-12-26 06:07
state: merged
updated: 2026-12-26 09:42
worktree: ../koopa-rs-t0637-openesql-options
branch: t0637-openesql-options
depends: T0624
claims: crates/cobaltite-description/src/sql.rs (OpenESQL options), docs/using/input openesql.md, docs/unspecified-inventory.tsv
---

## Brief

Left by T0624 (tasks/T0624-*.md, Open). Valid Micro Focus code refused as "not yet". Also: the inventory has no rows for USQ081 to USQ090, though the registry has the points; add them and a test that every registered code has a row, if none exists.

## Time
- 2026-12-26 06:07 → 06:24 procobol-engineer (17 min; then stopped by the usage limit)
- 2026-12-26 08:28 → 08:43 procobol-engineer (11 min for this task, 4 for T0601)
- 2026-12-26 08:50 → 08:55 procobol-engineer (review; 3 min for this task, 1 for T0601)
- 2026-12-26 09:32 → 09:42 procobol-engineer (EC2 round; 8 min for this task)

## Log
- 2026-12-26 08:43 procobol-engineer: session 1 (06:07) pages, web search and production code in Rust and Java; session 2 (08:28) tests, registry, inventory, docs. Interleaved with T0601 in the same files; the session time is split about 3 to 1.
- 2026-12-26 08:43 procobol-engineer: Unspecified.java: by a count of its byte code the one array initializer is at about 65 000 of the 65 535 bytes which Java allows a method with these 6 points, so the next few points of any task would not compile ("code too large"). tests/unspecified.rs now writes one method for each prefix. A batch which adds points regenerates the file; the rows themselves are unchanged. Not measured with javac.
- 2026-12-26 08:43 procobol-engineer: 31 registered points of all areas had no inventory row (USQ051, 077, 081 to 090, UDI007, 008, 069, UDT042 to 045, UFI015, USC047, USR001 to 010): rows added, not only USQ081 to 090. Test every_point_has_a_row_in_the_inventory.
- 2026-12-26 08:43 procobol-engineer: .playwright-mcp of the main checkout has console logs of 06:09 to 06:15 (ignored by git). The browser was shared with another agent, so they were left.
- 2026-12-26 08:55 procobol-engineer: review done, not compiled. MUST-FIX 1: java tests/sql.rs tracelevel_of_openesql_warns_as_run_does_dkf1742952517148. SET OPTION in the text of PREPARE or EXECUTE IMMEDIATE with answers is refused before an answer is looked for ("not supported yet", Rust and Java, any option); through ODBC as before, now with a test. DATEDELIM of a doubled quote is accepted, as erg1742952523196 says only "a single character". Stale sentences of unspecified-behaviour.md rewritten (13 measured points), blank line removed. progress 85: only the build, the runs and their fixes remain.
- 2026-12-26 09:42 procobol-engineer: EC2 green on the first run, no fix needed: check --workspace --tests 0 warnings, check with feature odbc 0 warnings; rules 203 in 15 binaries, java unspecified 2 (javac compiled it), description lib 71, interp sql 248, java sql 278, cli compile 20, input 49, json 20, odbc-test.sh 22 + 47 with PostgreSQL. Not run: Oracle suites, golden, NIST. Commit 0c9587cdf.

## Result
Commit 0c9587cdf (T0637 and T0601 together), tested on EC2; see the log.

- SET OPTION APPLICATION and HOST through ODBC (keywords by server; PostgreSQL has none for HOST, MySQL for neither); DATE, TIME, DATEDELIM, TIMEDELIM, TSTAMPSEP and DETECTDATE with answers (Rust and Java) and through ODBC.
- GET DIAGNOSTICS ROW_NUMBER, DB2_ROW_NUMBER, COLUMN_NUMBER. SET TRACELEVEL warns with answers too.
- Points: USQ098 (scope of SET OPTION; unguaranteed source-file), USQ099 (DEFAULT; directive), USQ100 (TIME EXTERNAL; none), USQ101 (no row or column; odbc), USQ102 (name also in the connection string; none). USQ103 is T0601.
- Still refused: DETECTDATE SERVER, "not supported yet", as the directive.
- Java: options with answers equal; ODBC tests in NOT_YET (T0514).
- Docs en/zh/ja: using/input/openesql.md, unspecified-behaviour.md (374 points, 628 rows), evidence/sql.md, dialects/compatibility/README.md; unspecified-inventory.tsv.
- Patch: scratchpad t0637/T0637-T0601-review.patch goes on top of T0637.patch; T0637-T0601-full.patch is the whole worktree now, both tasks. Folder C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0637. Commit the two tasks together.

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
- 2026-12-26 03:56 pm: created from T0624.
- 2026-12-26 04:10 pm: from the re-review of T0624: with [[sql]] answers instead of [database], SET TRACELEVEL gives no warning: add it here.
- 2026-12-26 06:07 pm: dispatched from main 43bb80a51, code first without the box (batch 280).
- 2026-12-26 08:30 pm: agent stopped by the usage limit (06:2x to 08:30, downtime); resumed.
- 2026-12-26 09:05 pm: written; sent to the OpenESQL reviewer.
- 2026-12-26 09:05 pm: for the merge of batch 280: Unspecified.java is generated with one method per code prefix from here on (64 KB limit of a Java method). T0640/T0641 and the T0632 worktree add points too: regenerate the file and recount points and inventory rows after the merge.

## Review
- 2026-12-26 08:50 reviewer (read-only, nothing compiled or run): 1 MUST-FIX, 4 NICE. T0601 has its own section.
- MUST-FIX 1. CobolSql.java:80-87 (warnOfTraces): that Java warns of SET TRACELEVEL with answers has no test. `set_tracelevel_with_answers_dkf1742952517148` reads take_warnings() of the Rust interpreter only, and `ran` of crates/cobaltite-java/tests/sql.rs does not compare standard error; tests/compile has no Java. If the hook is removed, or tells it twice, every test stays green. Add one to java tests/sql.rs, as `accepted_lob_points_warn_as_run_does_13_14_13_16`: exact stderr for levels 2 and 6 together, and empty for OFF.
- NICE 1. docs/unspecified-behaviour.md, "What the inventory shows" (and zh, ja): "No point has a measured value yet" and "The 15 GnuCOBOL points can simply be measured" do not fit the new rows (UDT044, UDT045, USQ051 are registered as measured; the table now has 3 + 14 GnuCOBOL).
- NICE 2. crates/cobaltite-interp/tests/sql/cases.rs:9963: an empty line is left where the row of SET OPTION DATE was.
- NICE 3. sql/date_options.rs `character`: the doubled quote is never undone, as `words` splits '''' into two words, so DATEDELIM '''' is refused as "other than one character" ("'" in double quotes works). Same in Java. Drop the replace or take the literal by `odbc::last_literal`.
- NICE 4. EXECUTE IMMEDIATE 'SET OPTION DATE EUR' with answers gets SQLCODE 0 from other-sql and sets nothing, without a word (date_setting takes only SqlAction::Execute); through ODBC it is refused. Refuse it with answers too, or make it a task.
- Checked by reading, no finding: USQ098 to USQ102 against zao1742952516965, gxg/lnr/erg/ica/kih/xcz and ykl1742952515265: each is unsettled by the pages. USQ098, 099, 101 are reached at the default, measured and unguaranteed; USQ100, 102 at all three levels and refused in each, with the reason in sql.toml; that they have no value is right. USQ102 and the rest through ODBC only run with a database (tools/odbc-test.sh).
- Unspecified.java: the rows of before are unchanged (1104, now 1122, the 18 new ones are USQ098 to 103), same order, decide() unchanged, each prefix once. Inventory: 374 points, 628 rows, sums by prefix and class right, each point has a row; 9 function names of the new rows exist. Java refuses the ODBC kinds when it reads the description (CobolDescription.java:1049), before the program runs. Docs in three languages and the compatibility table changed together. No compile error seen.
- 2026-12-26 09:18 pm: 1 MUST-FIX each sent back. T0601: the claim on warnings of a call without a row is withdrawn.
- 2026-12-26 09:34 pm: fixes written; sent for re-review.
- 2026-12-26 08:56 reviewer: re-review of T0637-T0601-review.patch (read-only, nothing compiled or run): PASS. The Java test compares standard error exactly (once for 2, 2 and 6; none for 0, OFF, DEFAULT and an error). SET OPTION in PREPARE or EXECUTE IMMEDIATE is refused only for OpenESQL and only when the first two words are SET OPTION, before used rows, values and answers, the same text in Rust and Java; other dynamic statements do not reach it; through ODBC dynamic_allowed refuses it as before. '''' and "'" right in Rust and Java, '' '' and 'A''B' refused. The 13 measured points are those of the registry. en, zh and ja agree.
- 2026-12-26 09:38 pm: re-review PASS; ready for the EC2 round.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
