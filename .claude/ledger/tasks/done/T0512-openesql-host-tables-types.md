---
id: T0512
title: "OpenESQL through ODBC: host tables, binary columns, COMP-1/2 as SQL_DOUBLE, texts cut with SQLWARN1"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 64
progress: 100
state: merged
updated: 2026-12-25 22:14
worktree: ../koopa-rs-t0512-openesql-odbc-tables
branch: t0512-openesql-odbc-tables
depends: T0511
commits: [9189a400b, 9a7568fc9]
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05120
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 20:59 → 21:41 runtime-engineer (42 min)
- 2026-12-25 21:41 → 21:50 reviewer (9 min, review of 9189a400b)
- 2026-12-25 21:51 → 22:13 runtime-engineer (22 min, review fixes)
- 2026-12-25 22:14 → 22:15 reviewer (1 min, re-review of 9a7568fc9)

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 21:05 evidence: host tables INSERT HRDBRHESQL0K (once per element set, SQLERRD(3) total), UPDATE HRDBRHESQL11, DELETE HRDBRHESQL0B, SELECT INTO HRDBRHESQL0T, FETCH HRDBRHESQL0I, PARAMARRAY default HRDBRHSQLO0V (VC 11.0 ja); binary GUID-54084BF1 (cut + SQLWARN1, fill x00); COMP-1 SQL_REAL / COMP-2 SQL_DOUBLE uie1742952528511 (VC 12.0); SQLWARN1 + "flag set if SQLCODE +1" iaf1742952518103 (VC 12.0), HRDBRHESQL15; 01004 HRDBRHESQL16. Indicator on a cut: no page found -> refused.
- 2026-12-25 21:15 code written (odbc.rs Raw params, driver.rs binary bind/fetch, to_odbc.rs tables/cut/binary/float), 4 ODBC tests appended to cases.rs, 3 existing ODBC assertions adapted (refusals replaced by behaviour), Java NOT_YET +4. Progress 45% (code done, tests not run, docs not done).
- 2026-12-25 21:30 EC2 runs: FETCH into tables gave cumulative SQLERRD(3) (sql.rs answered applies the Pro*COBOL rule to OpenESQL with tables) and 0 for a partial batch (tells_code of database answers) -> FETCH into host tables refused, see Notes. COMP-2 round trip needed SQL_C_DOUBLE fetch (psqlODBC text has 15 digits) -> ColumnKind::Float, double bytes into COMP-1/2. INSERT mixing tables and scalars is refused by the lowering already -> own check removed.
- 2026-12-25 21:38 tests: tools/odbc-test.sh -> description lib odbc 16/16, interp sql odbc 34/34; interp --test sql 213/213 (no ODBC); description --lib 58/58; java --test sql through_odbc 34/34; manual_pages 3/3; cargo check --workspace --tests and description+interp --features odbc 0 warnings. target/tmp removed. Commit 9189a400b. cases.rs: 4 new tests appended plus 4 small edits in existing OpenESQL ODBC tests (refusal assertions that are now behaviour), so not append-only; low conflict risk with T0559.

- 2026-12-25 21:49 reviewer: 9189a400b RETURNED, 3 must-fix. (1) FOR :n through ODBC: OpenESQL s.text keeps "FOR :N" (cf. call_with_tables_of_open_esql), to_odbc.rs:66-79 takes words[0]="FOR", so FOR :N INSERT/UPDATE/DELETE/SELECT INTO with tables is refused as "host tables other than those of INSERT ..." (misleading), and the text would reach the driver with FOR (no without_for as in to_database.rs:1408); openesql.md en/zh/ja claims SELECT INTO takes min(size, FOR, rows): untested and unreachable. Strip FOR (classification and text) and test FOR with INSERT and SELECT INTO, or refuse FOR with its own message and drop the claim. (2) to_odbc.rs cells(): a double beyond f32::MAX into COMP-1 is stored as +inf bytes (d as f32; only d.is_finite() checked), e.g. SELECT CAST(1E300 AS DOUBLE PRECISION) INTO :F1: refuse or error, and test. (3) The new "no page says" refusals (indicator on a cut, non-ASCII cut, SQLERRMC after a cut, cut besides another warning, SELECT INTO more/fewer rows, driver error in set k) have no search record in docs/evidence/sql.md (evidence.md) and are not USQ points (design.md policy; T0510/T0511/T0539 registered theirs): record the search; register them (default and non-default tests) or the PM decides to defer. Doubts: float columns now come as SQL_C_DOUBLE for every host, so REAL 0.1 into PIC V9(9) gives .100000001 (was .1 from the driver's text) and PIC X gets other digits, untested and no page (suggest the double only into COMP-1/2); hexadecimal COMP-1/2 param branch untested; USQ033 through ODBC tested only at the default, at a non-default level fitted_cell returns None so no GUID-54084BF1 cut/fill (no non-default USQ033 test anywhere); DELETE SQLERRD(3) total cited to HRDBRHESQL0B, which is silent (iaf1742952518103 "rows affected" is the source); +1 for 01004 rests on fne1742952527671 ("class 01 ... SQLCODE of 1"), not on the iaf quote; en openesql.md still says "Columns come back as text (SQL_C_CHAR)". OK: the 4 edited existing assertions are refusals turned behaviour (not weakened); Java NOT_YET +4 and java_refuses_openesql_through_odbc_bcj1764777205979; listed refusals are reached by their tests before host variables change (FETCH and other-statement refusals before the driver); docs en/zh/ja agree, cell stays ◐, todo narrowing accurate; tests appended, no stolen #[test]; no vendor comparison; no Cargo change.
- 2026-12-25 22:13 review fixes, commit 9a7568fc9: (1) FOR :n stripped (to_database::without_for, now pub(super)) for classification and the text sent; value index counts the FOR scalar; tested FOR :N INSERT/SELECT INTO/UPDATE/DELETE (2 of 3 elements) and FOR 2 SELECT INTO of 3 rows (USQ085). FOR larger than the tables stays refused by row_count in sql.rs (before from_odbc; HRDBRHESQL0K says FOR is the maximum, so min would be right: sql.rs is T0559/T0576 ground, not changed). (2) COMP-1 beyond f32::MAX -> USQ088. (3) USQ081 indicator on a cut, USQ082 non-ASCII cut, USQ083 SQLERRMC after a cut, USQ084 cut + other warning, USQ085/086 SELECT INTO tables more/fewer rows, USQ087 driver error in set k, USQ088: sql.toml (scope MF, no value), each at its place at default and unguaranteed in cases.rs, registry test openesql_cuts_and_host_tables_through_odbc_iaf1742952518103_hrdbrhesql0t, Unspecified.java regenerated, counts 340/USQ 58 en/zh/ja, search record docs/{,zh/,ja/}evidence/sql.md. (4) Odbc::as_doubles: SQL_C_DOUBLE only for COMP-1/2 columns; REAL 0.1 into PIC V9(9) displays .100000000 (tested). (5) DELETE SQLERRD(3) cited to iaf1742952518103, +1 for 01004 to fne1742952527671, SQL_C_CHAR sentence fixed en/zh/ja. Optional: USQ033 at unguaranteed through ODBC tested (no value, so set_host refuses at every level; fitted_cell returning None is right). Hex COMP-1/2 param test not added. Tests: odbc-test.sh description lib odbc 16/16, interp sql odbc 34/34; interp --test sql 213/213; description --lib 58/58; java sql through_odbc 34/34; java unspecified 2/2; rules unspecified_sql 17/17, manual_pages 3/3; check workspace --tests and description+interp --features odbc 0 warnings; target/tmp removed.

- 2026-12-25 22:14 reviewer: re-review of 9a7568fc9: PASS. Must-fix 1 (FOR :n): without_for applied before classification and to the text sent; value offsets count scalars (FOR host) as 1; FOR tested with INSERT, SELECT INTO, UPDATE, DELETE (count of inserted rows proves the offsets). Must-fix 2: a double beyond COMP-1 is USQ088, tested at default and unguaranteed with no output. Must-fix 3: USQ081-USQ088 in sql.toml (MF, no value, refused at every level), registry test, Unspecified.java, search record in evidence/sql.md en/zh/ja, each place reached at default and unguaranteed. Doubts resolved: floats as SQL_C_DOUBLE only for COMP-1/2 (as_doubles; REAL 0.1 into PIC V9(9) = .100000000 tested); USQ033 via ODBC at unguaranteed tested (no value, refused); citations iaf1742952518103 / fne1742952527671; openesql.md SQL_C_CHAR sentence fixed. Left to T0576/T0580 as agreed (FOR larger than tables, FETCH into tables, EXECUTE/OPEN/CALL tables, VARBINARY, hexadecimal COMP-1/2 test).

## Result
Commit 9189a400b on t0512-openesql-odbc-tables. OpenESQL through ODBC now runs: host tables of INSERT / searched UPDATE / DELETE (once per element set, SQLERRD(3) total, all sets SQL_NO_DATA = 100) and SELECT INTO (exactly n rows, or none = 100); COMP-1 as SQL_REAL, COMP-2 as SQL_DOUBLE, SQL TYPE BINARY as SQL_BINARY; float columns as SQL_C_DOUBLE into COMP-1/2 exactly; binary columns into SQL TYPE BINARY / PIC X with PICXBINARY (cut with SQLWARN1, filled with X"00", GUID-54084BF1); texts cut into PIC X with +1, SQLWARN1, 01004 (iaf1742952518103, HRDBRHESQL16).
Refusals added, each reached by a program in crates/cobaltite-interp/tests/sql/cases.rs (need COBALTITE_ODBC, tools/odbc-test.sh):
- host tables other than INSERT/UPDATE/DELETE/SELECT INTO (EXECUTE USING :NUMS) -> host_tables_through_odbc_hrdbrhesql0k
- FETCH into host tables (SQLERRD(3) would be cumulative) -> host_tables_through_odbc_hrdbrhesql0k
- SELECT INTO with more rows than the tables / fewer but some -> host_tables_through_odbc_hrdbrhesql0k
- driver error in set k of n (PARAMARRAY) -> host_tables_through_odbc_hrdbrhesql0k
- binary cut with an indicator; binary column into a non-PIC X host -> binary_columns_through_odbc_guid_54084bf1
- text cut with an indicator; non-ASCII cut; SQLERRMC read after a cut; cut besides 21000 -> texts_cut_through_odbc_iaf1742952518103
- SQL_NO_TOTAL with SQL_SUCCESS for a binary column (driver) -> unit test lengths_of_sqlgetdata_of_binary_columns (psqlODBC never gives it, as for the existing got())
Refusals removed (now behaviour): blanket "host tables", "floating-point host variable ... not bound as SQL_DOUBLE yet", "a binary column", "the text of N bytes ... cutting it is not done yet"; their assertions changed (no other occurrences in the repo).
USQ033 (PIC X without PICXBINARY) is now also reached through ODBC at the default level (place not moved).
Java: runtime unchanged; the ODBC kinds stay refused before running (crates/cobaltite-java/tests/descriptions.rs); 4 new names in NOT_YET of crates/cobaltite-java/tests/sql.rs.
Docs: docs/{,zh/,ja/}using/input/openesql.md, docs/{,zh/,ja/}dialects/compatibility/README.md (cell stays ◐), docs/todo.md item narrowed.
Review fixes 9a7568fc9: FOR :n with host tables through ODBC (tests in host_tables_through_odbc_hrdbrhesql0k); the no-page refusals above are now the points USQ081 (indicator on a cut), USQ082 (non-ASCII cut), USQ083 (SQLERRMC after a cut), USQ084 (cut + other warning), USQ085/USQ086 (SELECT INTO tables more/fewer rows), USQ087 (driver error in set k), plus USQ088 (double beyond COMP-1), each tested at its place at the default and at unguaranteed; floating columns as SQL_C_DOUBLE only for COMP-1/2.
Open: FETCH into host tables (needs the sql.rs fix in Notes, T0576); host tables of EXECUTE/OPEN/CALL; VARBINARY host variables (semantics gap); FOR larger than the tables is refused by row_count (sql.rs) where HRDBRHESQL0K/0T make FOR a maximum (min would be right); hexadecimal COMP-1/2 parameters untested.

## Notes for others
- 2026-12-25 21:40 T0512 for PM (sql.rs belongs to T0559, not edited): answered() in crates/cobaltite-description/src/sql.rs, FETCH branch ("That of Oracle and HiRDB is for all which were fetched so far"), makes SQLERRD(3) cumulative for OpenESQL FETCH into host tables too (condition n.is_some() || s.oracle.is_some()), with answers and with a database, while OpenESQL FETCH HRDBRHESQL0I gives "the number of rows actually fetched" by this FETCH. Likely a wrong-result MF defect (high). After that fix FETCH into tables through ODBC can be enabled; the SQLCODE of a partial batch (answers path 100, database answers keep 0 by tells_code) needs a decision too.
- 2026-12-25 21:40 T0512 observation, not investigated: with kind = "postgresql", no connect and no CONNECT, SQL{CALL P(:NAMES)} ended Ok(0) without -19701 or a refusal (seen in open_esql_through_odbc_without_a_driver); CALL through ODBC should be refused as "this statement".
- 2026-12-25 20:59 pm: dispatched from main 5b64b76ce (load-based fill while batch 271 runs).
- 2026-12-25 21:40 pm: 9189a400b verified; review dispatched. Follow-ups T0576 (cumulative SQLERRD(3) on OpenESQL FETCH into tables, enable FETCH) and T0577 (CALL with no connection ends 0 silently).
- 2026-12-25 21:49 pm: review must-fix sent back (FOR :n stripped and tested; COMP-1 infinity; register new points from USQ081 with search record; float columns as double only for COMP-1/2; citations). USQ080 stays with T0575.
- 2026-12-25 22:13 pm: 9a7568fc9 verified (clean tree); re-review sent. FOR larger than tables → T0576; EXECUTE/OPEN/CALL host tables, VARBINARY, hex COMP-1/2 test → T0580.
- 2026-12-25 22:15 pm: re-review PASS (a468e88fa20fa6a57); ready-to-merge at 9a7568fc9 (batch 273).
- 2026-12-25 23:45 pm: merged in batch 273 (main 91307ac59).
