---
id: T0511
title: "OpenESQL through ODBC: scrollable cursors, CURRENT OF, SET CONNECTION, statement prefixes"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 35
progress: 100
state: merged
started: 2026-12-25 16:22
updated: 2026-12-25 16:57
finished: 2026-12-25 16:57
commits: [2ae68c03a, d33a8e343]
worktree: ../koopa-rs-t0511-openesql-scroll
branch: t0511-openesql-scroll
depends: T0510
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05110
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 16:22 → 16:47 runtime-engineer (25 min)
- 2026-12-25 16:47 → 16:57 runtime-engineer (10 min)
- 2026-12-25 16:58 → 17:12 reviewer (14 min, review)

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 16:22 runtime-engineer: started; reading T0510 result, to_odbc.rs, openesql.md.
- 2026-12-25 16:28 runtime-engineer: pages read: FETCH (wyi1742952484157 / HRDBRHESQL0I: NEXT, PREVIOUS, PRIOR, FIRST, LAST; no more rows 100/02000), SET CONNECTION (yfj1742952516683 / HRDBRHESQL0W), DECLARE CURSOR (vrs1742952484075: SCROLL "selects a scroll option, other than FORWARD, that is supported by the driver"), positioned UPDATE (bmh1742952517431: ODBC cursor names = COBOL names). Plan this round: SET CONNECTION; scrollable cursors declared SCROLL/KEYSET/DYNAMIC/STATIC with FETCH NEXT/PRIOR/FIRST/LAST (SQLFetchScroll). WHERE CURRENT OF and statement prefixes probably left open (box cap 17:47). USQ072/073 not taken: registering needs docs/unspecified-behaviour.md, claimed by T0518. Adds field scroll_option to runtime Cursor (cobaltite-runtime sql.rs, cobaltite-ir sql.rs cursor_of; not claimed by others).
- 2026-12-25 16:37 runtime-engineer: code written (odbc.rs Scrolling/Orientation/set_connection, driver.rs open_scrolling/fetch_scroll/set_current, to_odbc.rs SET CONNECTION + scroll OPEN/FETCH, runtime+ir scroll_option), tests set_connection_through_odbc_yfj1742952516683, scrollable_cursors_through_odbc_wyi1742952484157, unit names_of_set_connection_yfj1742952516683; Java NOT_YET +2; docs en/zh/ja partly. First EC2 run: compile error (runtime Cursor::map missing field), fixed; rerunning odbc-test.sh. progress 55 (code+tests written, not yet green; docs half).
- 2026-12-25 16:41 runtime-engineer: observed psqlODBC: STATIC and KEYSET work; SQL_ATTR_CURSOR_SCROLLABLE gives HYC00 (so SCROLL refused), DYNAMIC gives 01S02 (refused). Tests pinned to that. EC2: odbc-test.sh description lib odbc 12/12, interp sql odbc 22/22; cobaltite-java not_yet_are_tests 1/1; interp sql "scroll" 4/4; cargo check --workspace --tests no warnings; manual_pages 3/3 after dropping the wyi1742952484157 exemption (now named by a test).
- 2026-12-25 16:47 runtime-engineer: committed 2ae68c03a. progress 70 (basis: brief items SET CONNECTION and scrollable cursors done; WHERE CURRENT OF and statement prefixes open).
- 2026-12-25 16:56 runtime-engineer: USQ072 registered per PM (refuse default, unguaranteed minus-19701, measured no source); EC2: cobaltite-rules all ok (unspecified_sql incl. new test), java unspecified 2/2 after regenerating Unspecified.java, odbc-test 12/12 + 22/22, check --workspace --tests no warnings. Committed d33a8e343. Scope closed: rest to T0539 (WHERE CURRENT OF, BEHAVIOR scroll) and T0540 (prefixes); progress 100 at this scope.

- 2026-12-25 17:12 reviewer: review of 2ae68c03a + d33a8e343 (c15f90841..d33a8e343, read-only) -> PASS. Checked: USQ072 literal decide in odbc_set_connection before set_current, reached at default (nothing after BEFORE) and unguaranteed (-19701, current kept), with and without a connection; registry default/measured(NoSource)/unguaranteed; SET CONNECTION dispatched before the no-current -19701 check, works after CONNECT RESET of the current; scroll attribute set by SQLSetStmtAttr before bind/SQLExecDirect, non-SUCCESS (HYC00, 01S02) refused, handle freed, tested for SCROLL and DYNAMIC; BEHAVIOR-only, SENSITIVE/INSENSITIVE (counts_rows Some only with sensitivity on a scrolling cursor) and FETCH ABSOLUTE refused before the query/fetch, tested; FETCH NEXT/PRIOR/FIRST/LAST and 100/02000 pinned for STATIC and KEYSET; PREVIOUS keeps its existing refusal; Java NOT_YET x2 naming T0514; page IDs in tests; exemption wyi1742952484157 dropped; docs en/zh/ja agree, CJK spacing ok; todo narrowed. serde default on Cursor.scroll_option keeps old JSON readable; the index cache key hashes the executable (index_cache::tool), so no bump is needed, and the runtime Cursor is not in the index output.
  Follow-ups (not blocking): (a) SCROLL is refused with psqlODBC (HYC00) although the page lets OpenESQL pick any driver-supported option; which one is unsettled, so it could become a registered point (refuse default; unguaranteed e.g. STATIC) instead of a plain refusal, as USQ072 was. Same for DYNAMIC answered with 01S02. (b) FETCH/CLOSE of a cursor opened at another connection than the current (now easy with SET CONNECTION, possible before through a second CONNECT) runs at the cursor's connection without a page; the analogue of USQ065 for cursors (HRDBRHESQL08 says only AT switches). (c) The NULL-host-variable branch of SET CONNECTION has no test; likely unreachable without an indicator in the grammar.

## Result
Done at this scope (PM 2026-12-25): SET CONNECTION and scrollable cursors. WHERE CURRENT OF and BEHAVIOR scrolling moved to T0539, statement prefixes to T0540.
USQ072 (PM request 16:47): SET CONNECTION to a name of no connection registered (sql.toml, value minus-19701 at unguaranteed; measured: no source). Place: to_odbc.rs odbc_set_connection, literal decide("USQ072"); accepted gives own_code -19701 "Connection name not found". Tests: set_connection_through_odbc_yfj1742952516683 (default refused, unguaranteed -19701, before and after CONNECT), registry set_connection_to_no_connection_of_openesql_yfj1742952516683 (default, measured, unguaranteed), sql_points_and_their_scopes (41, MF list). Docs en/zh/ja: unspecified-behaviour.md (312 points, USQ 41, row, section, inventory 552/62/502, USQ 64/60), evidence/sql.md, openesql.md, compat note 19; inventory.tsv +1; Unspecified.java regenerated. Merge note: T0518 also edits unspecified-behaviour.md: take the union and recount.

Commit 2ae68c03a on t0511-openesql-scroll (from main c15f90841).

Done:
- SET CONNECTION name | DEFAULT | :host through ODBC chooses the current connection (yfj1742952516683 / HRDBRHESQL0W); also after CONNECT RESET of the current one while others are open. Driver: `Odbc::set_current`; parsing `odbc::set_connection`.
- Scrollable cursors: DECLARE ... SCROLL/KEYSET/DYNAMIC/STATIC asks the driver before the query runs (SCROLL = SQL_ATTR_CURSOR_SCROLLABLE, the others SQL_ATTR_CURSOR_TYPE; vrs1742952484075); FETCH NEXT/PRIOR/FIRST/LAST via SQLFetchScroll, no row = 100/02000 (wyi1742952484157 / HRDBRHESQL0I). New field `scroll_option` on runtime `Cursor` (serde default), set in ir `cursor_of` (outside my claims, unclaimed by others).

Refusals added and the tests that reach them (all before the driver runs the statement; nothing printed after):
- SET CONNECTION to a name of no connection (before any CONNECT and after): set_connection_through_odbc_yfj1742952516683. Plain refusal, not a registered point (see Notes).
- Driver does not take the scroll option as it is (psqlODBC: SCROLL HYC00, DYNAMIC 01S02), at SQLSetStmtAttr before SQLExecDirect: scrollable_cursors_through_odbc_wyi1742952484157 (last loop).
- Cursor which scrolls only by BEHAVIOR (FOR UPDATE), SENSITIVE/INSENSITIVE, FETCH other than NEXT/PRIOR/FIRST/LAST (message changed; ABSOLUTE): same test, refusal loop.
- Removed from not_done_through_odbc_yet_hrdbrhsqlo0b: the old "a scrollable cursor" and "FETCH other than FETCH NEXT" cases.
- Unreachable SET CONNECTION form is an internal error (unit names_of_set_connection_yfj1742952516683).
Java: ODBC kinds already refused before running; 2 new tests in NOT_YET naming T0514.
Tests (EC2): odbc-test.sh 12/12 + 22/22, java not_yet_are_tests 1/1, interp sql scroll 4/4, manual_pages 3/3, check --workspace --tests no warnings.
Docs en/zh/ja: using/input/openesql.md (SET CONNECTION bullet, scroll sub-bullets, CONNECT RESET line, not-yet list), dialects/compatibility/README.md note 19, todo.md item narrowed; manual_pages_exempt.tsv -1.
Open: WHERE CURRENT OF (psqlODBC needs an updatable cursor, i.e. the concurrency of BEHAVIOR's primitives, and the cursors FOR UPDATE scroll by BEHAVIOR, which is not passed yet); statement prefixes (not parsed: grammar work, golden full); cursors that scroll by BEHAVIOR (KEYSET/DYNAMIC from UPD_CURSOR etc.); SENSITIVE/INSENSITIVE (SQL_ATTR_CURSOR_SENSITIVITY). Remaining estimate ~2 h for WHERE CURRENT OF + BEHAVIOR scroll; prefixes separate (grammar).

## Notes for others
- 2026-12-25 16:21 pm: dispatched after batch 264 (main c15f90841).
- 2026-12-25 16:47 runtime-engineer: USQ072/USQ073 not used. SET CONNECTION to an unknown name (-19701 vs -19702) is a plain refusal; registering it as USQ072 needs docs/unspecified-behaviour.md, which T0518 claims: PM to decide (follow-up). Touched outside claims: crates/cobaltite-runtime/src/sql.rs (Cursor.scroll_option + map), crates/cobaltite-ir/src/sql.rs (cursor_of, 4 lines), crates/cobaltite-java/tests/sql.rs (NOT_YET +2), crates/cobaltite-rules/tests/manual_pages_exempt.tsv (-1 line). Merge with T0529 (same to_odbc.rs): my hunks are the SET CONNECTION dispatch, OPEN scroll, FETCH arm, new fn odbc_set_connection; Odbc trait gained 3 methods (driver.rs open/fetch split into opened/fetched).
- 2026-12-25 16:47 pm: 2ae68c03a reported (SET CONNECTION, scroll options). Asked to register USQ072 (unknown SET CONNECTION name). Remaining split: T0539 WHERE CURRENT OF + BEHAVIOR scrolling, T0540 statement prefixes.
- 2026-12-25 16:57 pm: d33a8e343 verified; review dispatched. Batch 266 (T0506, T0522) started.
- 2026-12-25 17:00 pm: review PASS (d33a8e343); ready-to-merge (next batch). Follow-ups (a) -> T0545, (b) -> T0539 note.
- 2026-12-25 17:17 pm: in batch 267.
- 2026-12-25 17:18 pm: batch 267 stopped before the test (registry conflicts with e14d504f4, about 45 min needed, box stops 17:47). Next box round, first thing.
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
