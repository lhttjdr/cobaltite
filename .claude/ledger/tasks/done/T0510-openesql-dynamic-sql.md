---
id: T0510
title: "OpenESQL through ODBC: dynamic SQL (PREPARE, EXECUTE, EXECUTE IMMEDIATE, DESCRIBE)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0510-openesql-dynamic
branch: t0510-openesql-dynamic
depends: T0509
commits: [bfa3945db, f188df0e7]
claims: crates/cobaltite-description sql/odbc + to_odbc.rs, cobaltite-interp sql (OpenESQL), tests, docs/using/input/openesql.md, compatibility README
---

## Brief

T05100
Find the OpenESQL pages first (VC 12.0 / 11.0 ja; SE 4.0 SP2), cite them in tests. Run through ODBC against PostgreSQL (tools/odbc-test.sh). Java: refuse as "not in Java yet" before running (T0514 ports it). Every refusal added: list it in Result with the test that reaches it. Docs en/zh/ja; compatibility table.

## Time
- 2026-12-25 15:10 → 15:37 runtime-engineer (27 min)
- 2026-12-25 15:40 → 15:58 reviewer (18 min, review)
- 2026-12-25 16:00 → 16:06 reviewer (6 min, re-review)
- 2026-12-25 15:38 → 15:54 runtime-engineer (16 min, review fixes)

## Log

- 2026-12-25 pm: created by splitting T0498 (OpenESQL part 2).
- 2026-12-25 15:12 runtime-engineer: started; reading OpenESQL code and manuals.
- 2026-12-25 15:24 runtime-engineer: pages: PREPARE jmt1742952515913/HRDBRHESQL0M, EXECUTE xhp1742952515067/HRDBRHESQL0G, EXECUTE IMMEDIATE ezh1742952515167/HRDBRHESQL0H, OPEN xth1742952515813/HRDBRHESQL0L, DESCRIBE elf1742952514882/HRDBRHESQL0C, SQLCODE values hqm1742952528237 (-19957 empty text, -19199, -19313), SE 4.0 SP2/5.1 dbdyna.htm. Code written: Odbc prepare/prepared/execute_prepared/execute_immediate; to_odbc arms; points USQ063 (EXECUTE of a query), USQ064 (text/USING not allowed); SQLDA through ODBC refused before conversion; 3 interp tests. DESCRIBE stays refused (SQLTYPE mapping is a follow-up). progress 55 (code+tests written, not compiled; docs, registry docs left).
- 2026-12-25 15:35 runtime-engineer: EC2: check --workspace --tests 0 warnings; tools/odbc-test.sh description 11/11, interp sql odbc 19/19; rules unspecified_sql 10/10, unspecified 20/20, manual_pages 3/3; java unspecified 2/2 (Unspecified.java regenerated), java sql (not_yet+odbc) 20/20. Committed bfa3945db. progress 90 (brief done but DESCRIBE/SQLDA, which stays refused).

- 2026-12-25 15:58 reviewer: review of bfa3945db (read-only) -> RETURN, 2 must-fix:
  1. to_odbc.rs:554-570 dynamic_done: the SQLSTATE/TESTSQLSTATE refusal after +1 comes after the driver executed the statement (EXECUTE IMMEDIATE, and EXECUTE under USQ063=unguaranteed). E.g. program reading SQLSTATE, AUTOCOMMIT on, EXECUTE IMMEDIATE 'INSERT INTO T VALUES (1) RETURNING K': row committed, then refused. Rule: nothing runs before a refusal. Decide before executing (columns known from SQLNumResultCols after SQLPrepare, as EXECUTE already has), or justify and test the order.
  2. driver.rs:529-533 vs to_odbc.rs:301: EXECUTE runs the prepared handle at the connection of PREPARE (and touches that one), while OPEN of a cursor of the same prepared query re-sends the text at the current connection. Scenario: CONNECT ... AS A, PREPARE S1, CONNECT ... AS B, EXECUTE S1 -> runs at A; OPEN C1 (FOR S1) -> runs at B. No page cited for either; refuse (or a point) when the current connection is not that of PREPARE, with a test, or cite the page and make both agree.
  Minor: to_odbc.rs:53 `|| s.through.is_some()` is now unreachable (sql.rs refuses first): drop that half. dynamic_done Ok((_, true)) skips `called`, so SUCCESS_WITH_INFO warnings of that call are lost (doubt). EXECUTE IMMEDIATE with a host variable / SELECT INTO only unit-tested (same decide place as the marker case, acceptable).
  Checked OK: USQ063/USQ064 literal decide, place tests at default and unguaranteed, registry default/measured/unguaranteed; refusals before the driver; SQLDA refusal before in_sqlda; CONNECT RESET cleanup and failed PREPARE keep session and driver in step (defect message unreachable); +1/0 for discarded rows; markers outside quotes/comments; Java NOT_YET x3 naming T0514; docs en/zh/ja agree, CJK spacing ok; compatibility note 19 updated (stays half); todo narrowed.

- 2026-12-25 15:54 runtime-engineer: review fixes committed f188df0e7. EC2: check --workspace --tests 0 warnings; odbc-test description 11/11, interp sql odbc 20/20 (twice); rules unspecified_sql 10/10, unspecified 20/20, manual_pages 3/3; java unspecified 2/2, java sql (not_yet+odbc) 21/21.
- 2026-12-25 16:05 reviewer: re-review of f188df0e7 (bfa3945db..f188df0e7, read-only) -> PASS. (1) rows_allowed runs before the driver executes (EXECUTE IMMEDIATE: SQLPrepare under the IMMEDIATE name, refusal, unprepare; EXECUTE at USQ063=unguaranteed); side-effect test checks count 0 then +1/1 without SQLSTATE. (2) USQ065 prepared_here, literal decide, reached for EXECUTE and OPEN at the default and at unguaranteed, before markers/USQ063/scroll checks; measured covered by sql_points_are_refused_at_every_level (count 37); Java NOT_YET added; docs en/zh/ja. Minors done (to_odbc.rs:53 dead half removed, +1 via called). Cosmetic only: prepared_here with no current connection prints an empty name.

## Result
Review fixes f188df0e7: (1) SQLSTATE/TESTSQLSTATE refusal now before the driver executes a dynamic statement with a result set (EXECUTE IMMEDIATE prepared first; EXECUTE at USQ063=unguaranteed checked too); +1 path keeps warnings via `called`; test in dynamic_sql_through_odbc_jmt1742952515913: INSERT ... RETURNING under AUTOCOMMIT, refused for EXECUTE IMMEDIATE, TESTSQLSTATE and EXECUTE at USQ063=unguaranteed, count shows nothing written. (2) USQ065 (no value, refused at every level) at to_odbc.rs prepared_here for EXECUTE and OPEN of a prepared cursor when the current connection is not that of PREPARE: prepared_at_another_connection_through_odbc_usq065 (default + unguaranteed, both verbs; same connection runs); registry count 37. Minor: `s.through` check dropped; execute_immediate removed from Odbc. Test tables of my tests renamed (CBL_ODBC_D clashed with picxbinding test). Docs en/zh/ja updated (306 points, USQ 37, inventory 547). Merge note now also USQ065.

Commit bfa3945db on t0510-openesql-dynamic (from main e293fbb5e).

Done: PREPARE (SQLPrepare, kept per connection), EXECUTE USING host variables, EXECUTE IMMEDIATE (rows discarded, +1 if a row came, 0 for none), OPEN of a cursor of a prepared query with USING, through ODBC (PostgreSQL). Empty text -19957 (hqm1742952528237). After CONNECT RESET the statements of the connection are no longer prepared. Pages: PREPARE jmt1742952515913/HRDBRHESQL0M, EXECUTE xhp1742952515067/HRDBRHESQL0G, EXECUTE IMMEDIATE ezh1742952515167/HRDBRHESQL0H, OPEN xth1742952515813/HRDBRHESQL0L; SE 4.0 SP2 and 5.1 WP2 dbdyna.htm.

Refusals added and the tests that reach them (all before the driver):
- USQ063 (EXECUTE of a statement with a result set; unguaranteed: discarded) at to_odbc.rs ExecutePrepared: execute_of_a_query_through_odbc_usq063 (default refused, unguaranteed +1/0, notice); registry dynamic_sql_of_openesql_xhp1742952515067_jmt1742952515913 (default, measured=NoSource, unguaranteed).
- USQ064 (text with SELECT INTO/host variable/comment for PREPARE, parameter marker for EXECUTE IMMEDIATE; USING count != markers for EXECUTE and OPEN; unguaranteed: as-written) at dynamic_allowed and markers_match: dynamic_sql_through_odbc_usq064 (6 cases, both levels, observed psqlODBC answers pinned); unit texts_of_dynamic_sql_jmt1742952515913_ezh1742952515167.
- Not yet: dynamic text not a query or AS_WRITTEN statement (PREPARE COMMIT, EXECUTE IMMEDIATE CALL), dynamic WHERE CURRENT OF, text without a statement: not_done_through_odbc_yet_hrdbrhsqlo0b.
- SQLSTATE (or TESTSQLSTATE) after +1 of discarded rows: dynamic_sql_through_odbc_jmt1742952515913.
- SQLDA with ODBC: DESCRIBE, PREPARE INTO (from_odbc, existing) and USING/INTO DESCRIPTOR (moved to sql.rs before the SQLDA is read; it slipped past before): dynamic_sql_through_odbc_jmt1742952515913 (4 statements).
- EXECUTE after CONNECT RESET: existing "the statement S1 is not prepared": dynamic_sql_through_odbc_jmt1742952515913.
Shared code changed: Odbc trait (+prepare, prepared, execute_prepared, execute_immediate; only impl driver.rs); from_odbc gets `other`; sql.rs sets `other` for PREPARE with an ODBC database. Java: refuses ODBC kinds before running (existing java_refuses_openesql_through_odbc_bcj1764777205979); 3 new tests in NOT_YET naming T0514.
Tests (EC2): see log 15:35.
Docs (en/zh/ja): using/input/openesql.md, unspecified-behaviour.md (305 points, USQ 36, rows, sections, inventory 546), evidence/sql.md, dialects/compatibility/README.md note 19; todo.md item narrowed; unspecified-inventory.tsv +2; Unspecified.java regenerated.
Merge note: T0508 holds USQ060-062 (not in main): take the union in sql.toml, unspecified_sql.rs (count 36+3, MF list unchanged by T0508, exclusion list), Unspecified.java (regenerate), unspecified-behaviour.md table/counts/inventory numbers, inventory.tsv.
Open: DESCRIBE / PREPARE INTO / USING DESCRIPTOR through ODBC (needs the ODBC type to SQLTYPE/SQLLEN map with DESCRIBEDTCHAR, DESCRIBEDTREC, DESCRIBEVARCHAR49, DESCRIBEVARCHARPICX, BEHAVIOR; HRDBRHESQL18, HRDBRHESQL0C) - proposed follow-up task.

## Notes for others
- 2026-12-25 15:10 pm: dispatched (main e293fbb5e).
- 2026-12-25 15:40 pm: verified bfa3945db (24 files, clean tree, trailer ok). USQ063/USQ064 taken; next free USQ065. Review dispatched. Merge note: combine with USQ060-062 from batch 262 (counts, Unspecified.java regen, inventory). DESCRIBE/PREPARE INTO/USING DESCRIPTOR via ODBC -> T0529.
- 2026-12-25 15:43 pm: review returned 2 must-fix (refusal after execution in dynamic_done; EXECUTE vs OPEN connection mismatch). Sent back to author.
- 2026-12-25 15:54 pm: fix f188df0e7 verified; re-review sent. USQ065 taken here. Assigned USQ066 T0506, USQ067 T0522, USQ068-069 T0523/T0524; T0473 has USQ057.
- 2026-12-25 15:55 pm: re-review PASS (f188df0e7); ready-to-merge (batch 264).
- 2026-12-25 16:20 pm: merged in batch 264 (main c15f90841).
