---
id: T0522
title: "Statements after COMMIT/ROLLBACK RELEASE run instead of failing"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 59
progress: 100
state: merged
worktree: ../koopa-rs-t0522-after-release
branch: t0522-after-release
depends: T0508
commits: [25af98ee8, fae538e56, d6dde855c]
claims: crates/cobaltite-description/src/sql (statement dispatch), Java CobolSql dispatch
---

## Brief

After RELEASE (Pro*COBOL guide 3-11 COMMIT RELEASE, 3-12 ROLLBACK RELEASE) the program is logged off; 3-1 says a program must log on before it queries or changes data. Today later statements still run. Refuse (or give the Oracle error, if the guide names it) every statement after RELEASE until the next CONNECT. Build a page-backed list of statements that need no session (e.g. declarations, WHENEVER, VAR, TYPE, CONTEXT ALLOCATE?). Search the guide for the error a program gets (ORA-01012 not logged on?) before choosing refuse vs Oracle error; a gap no page settles becomes a point. Rust and Java.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 16:45 → 2026-12-25 16:55 procobol-engineer (10 min)
- 2026-12-25 15:49 → 2026-12-25 16:39 procobol-engineer (50 min)
- 2026-12-25 16:39 → 2026-12-25 16:46 reviewer (7 min)
- 2026-12-25 16:56 → 2026-12-25 16:57 reviewer (2 min)

## Log

- 2026-12-25 pm: created from T0508 report.
- 2026-12-25 15:49 procobol-engineer: started; reading dispatch code and guide pages.
- 2026-12-25 16:10 procobol-engineer: code done (sql.rs logged_off/ended_here, CobolSql.java loggedOff/endedHere, lob.rs FILE CLOSE ALL release check removed as unreachable), point USQ067 (PM: use 067), tests in cases.rs, unspecified_sql.rs, oracle.rs; docs en/zh/ja. Evidence: 10.2 3-1, 3-11, 3-12, Table E-2, 12-6, 12-8; Error Messages ORA-01012. Next: EC2 tests. progress 60 (code+docs written, no test run yet).
- 2026-12-25 16:23 procobol-engineer: EC2: check --workspace --tests 0 warnings; rules all + description all passed (unspecified_sql incl. new statement_after_release_3_1_3_11_3_12, manual_pages); interp sql 183/183, java sql 211/211 (after fixing commit_of_pro_cobol, which fetched after RELEASE and now meets USQ067), java unspecified 2/2 (Unspecified.java regenerated), cli input 48/48. Committed 25af98ee8 in t0522-after-release. Oracle suite (oracle-test.sh, task slot) running. progress 90.
- 2026-12-25 16:31 procobol-engineer: Oracle suite run 1: cobaltite-description 67+13 ok, oracle_sjis 8 ok, oracle 19/21: new a_statement_after_release_usq067 ok; with_the_database_and_with_the_answers and in_java_with_the_database failed only for tests/oracle/at.cbl, which ran AT DB1 SELECT after AT DB1 COMMIT WORK RELEASE (its -1012 came from Cobaltite's missing connection in oracle.rs, not the database). Removed that statement (at.cbl/.out/.toml), committed fae538e56; rerun of oracle-test.sh started (waits for the task-slot lock held by T0525).
- 2026-12-25 16:39 procobol-engineer: handed to review; Oracle rerun (after fae538e56) queued behind the task-slot lock, log on EC2 /tmp/t0522-o2.log (expect oracle 21/21). progress 95 (all done but the rerun result).

- 2026-12-25 16:43 procobol-engineer: Oracle rerun after fae538e56: description 67+13, oracle 21/21, oracle_sjis 8/8, no FAILED. progress 100.

- 2026-12-25 16:46 reviewer: review of 25af98ee8+fae538e56: RETURN, 3 must-fix. (1) sql.rs:2131 and CobolSql.java Lob case: logged_off(s, None) / loggedOff(s0, null) ignore the AT of LOB statements (10.2 E-42 to E-50: every LOB statement is `[AT [:]database] LOB ...`; ir statement_at sets s.at): `AT DB1 COMMIT WORK RELEASE` then `AT DB1 LOB READ` runs, and after a default RELEASE `AT DB1 LOB READ` (DB1 logged on) is refused. self.at is never set on the local path, so lob.rs:794/914 keys are stale from the previous statement; that stale key is also how the removed T0481 check was still reachable (`AT DB1 COMMIT WORK RELEASE` then `LOB FILE CLOSE ALL` at the default: refused before, now goes on with DB1's key). Resolve s.at into self.at before logged_off and lob_statement (Rust and Java); test AT LOB both ways. (2) sql.rs:2231-2234 and CobolSql.java `s.action.is("Open") ? cursor().at : s.at`: FETCH and CLOSE have no AT (ir: "a cursor is at the database of its DECLARE"), so they check the default session: `AT DB1 DECLARE C1 CURSOR`, OPEN C1, `COMMIT WORK RELEASE` (default only), `FETCH C1` is refused with USQ067 although DB1 is logged on. Use the cursor's database for Fetch/Close (and NextResultSet) as for Open; test it. (3) docs en/zh/ja unspecified-behaviour.md "the session is that of the database of AT and of the runtime context" is untrue for LOB statements and FETCH/CLOSE until (1) and (2) are fixed. Checked OK: exempt list matches Table E-2 purposes and 12-6/12-8; declarations, WHENEVER, CONTEXT USE stop in ir (pro_cobol::DECLARATIONS, contextUse); nothing is sent before the check (only local host-value reads); default, measured, unguaranteed tested at the place in cases.rs (Rust and Java via include!) and oracle.rs (DB and JDBC); non-AMERICAN rule consistent with the ORA-21560/22289 handling and tested; at.cbl removal only dropped a Cobaltite-made -1012 (AT DB2 never-connected case kept), real-DB coverage now in oracle.rs; USQ067 toml, Unspecified.java, inventory, compatibility bullets in 3 languages; no #[test] displaced. Doubts (not blocking): LOB ASSIGN and LOB FILE SET are locator-only by their E-2 purpose yet refused (conservative, allowed by policy); AT and context paths have no unguaranteed test (shared code).

- 2026-12-25 16:52 procobol-engineer: review fixes: LOB statements read their AT (take_at) before logged_off and lob_statement; FETCH/CLOSE/NextResultSet use the cursor's database (cursor_database, from Open.database or the DECLARE literal); Rust and Java; tests added (AT REMOTE LOB FILE CLOSE ALL both ways, FETCH/CLOSE of an AT REMOTE cursor both ways); docs en/zh/ja. check 0 warnings; interp sql 183/183, java sql 211/211. Committed d6dde855c. Oracle suite queued (/tmp/t0522-o3.log).

- 2026-12-25 16:55 procobol-engineer: Oracle suite after d6dde855c: description 67+13, oracle 21/21, oracle_sjis 8/8. Back to review.

- 2026-12-25 16:56 reviewer: re-review of d6dde855c (fae538e56..d6dde855c): PASS. (1) LOB statements: take_at/takeAt sets self.at from s.at before logged_off and lob_statement (Rust and Java); test AT REMOTE RELEASE refuses AT REMOTE LOB FILE CLOSE ALL while FILE CLOSE ALL at the default gives ORA-22289, and AT REMOTE runs after the default RELEASE. The T0481 check is now unreachable: lob.rs keys use the same (context, self.at) that logged_off already cleared. (2) FETCH/CLOSE/NextResultSet use cursor_database/cursorDatabase (the open entry's database, else the literal of the DECLARE); tested both ways (default RELEASE: FETCH and CLOSE of the REMOTE cursor run; AT REMOTE RELEASE: FETCH refused). (3) Docs en/zh/ja are now true and list the new tests; CJK spacing fine. Doubt, not blocking: a cursor that was never opened and is declared AT :host is checked against the default session (cursor_database gives None), so under unguaranteed, after a default RELEASE, its FETCH gets -1012 rather than the cursor error.

## Result

- Point: USQ067 `unspecified.sql.statement-after-release` (scope SQL; values ora-01012; unguaranteed accepts). Code taken per PM note (USQ063-065 T0510).
- Behaviour: after COMMIT or ROLLBACK ... RELEASE, per (runtime context, AT database), every statement which needs a session is refused before anything is sent (default, measured: no source) until CONNECT; unguaranteed gives SQLCODE -1012, SQLSTATE 72000, "ORA-01012: not logged on" (Error Messages 8.0.5 15-73, 19/21 72-15), executes nothing; NLS_LANG language other than AMERICAN refused at every level. Exempt: CONNECT, ALLOCATE, FREE, CONTEXT ALLOCATE/FREE, ENABLE THREADS, ANSI descriptor statements (10.2 Table E-2 E-3, 12-6, 12-8). Evidence: 10.2 3-1, 3-11, 3-12, 3-14, 9-10, Table 8-4, 14-10; recorded in docs/evidence/sql.md.
- Code: crates/cobaltite-description/src/sql.rs (logged_off, ended_here), lob.rs (T0481 FILE CLOSE ALL release check removed: unreachable now), crates/cobaltite-java/src/CobolSql.java (loggedOff, endedHere, same), Unspecified.java regenerated.
- Tests: cases.rs statements_after_release_3_11_3_12 (interp + Java), commit_of_pro_cobol updated (it fetched after RELEASE); unspecified_sql.rs statement_after_release_3_1_3_11_3_12; oracle.rs a_statement_after_release_usq067 (run + Java JDBC, both levels); tests/oracle/at.cbl no longer runs a statement after AT DB1 RELEASE.
- Docs en/zh/ja: unspecified-behaviour.md (table + paragraph), evidence/sql.md, using/input/sql.md, dialects/compatibility/README.md; docs/unspecified-inventory.tsv row.
- Follow-up (not in scope, wrong result): after RELEASE then CONNECT, cursors opened and statements prepared before RELEASE are still kept (mock: FETCH of an old cursor or EXECUTE of an old prepared statement runs); RELEASE "frees all resources (locks and cursors)" (3-11) and 9-10 says to re-prepare after "you log off and reconnect". Suggest a new high task.

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
- 2026-12-25 16:39 pm: 25af98ee8+fae538e56 verified; review dispatched while the Oracle rerun (/tmp/t0522-o2.log) waits for the task-slot lock. Cursors/prepared statements surviving RELEASE -> T0538.
- 2026-12-25 16:45 pm: review returned 3 must-fix (LOB AT ignored; FETCH/CLOSE use default session; docs). Sent back.
- 2026-12-25 16:57 pm: re-review PASS (d6dde855c); ready-to-merge (batch 266; full Oracle run there covers the pending rerun).
- 2026-12-25 17:16 pm: merged in batch 266 (main e14d504f4).
