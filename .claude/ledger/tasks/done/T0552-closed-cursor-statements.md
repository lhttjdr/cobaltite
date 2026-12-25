---
id: T0552
title: "Pro*COBOL: one consistent rule for statements on a closed cursor (made-up ORA-01001, CLOSE gives 0)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 58
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0552-closed-cursor
branch: t0552-closed-cursor
depends: T0538
claims: crates/cobaltite-description/src/sql/to_database.rs (~967 closed-cursor FETCH), crates/cobaltite-description/src/sql.rs (~3047 FETCH answer, not_freed comment), Java CobolSql equivalents, crates/cobaltite-cli/tests/oracle.rs (T0538 comment)
---

## Brief

From the T0538 review (Log 17:47 of tasks/T0538-cursors-survive-release.md). The same state, a statement on a closed cursor, is handled three ways:
- FETCH of a cursor closed by CLOSE or COMMIT gets an ORA-01001 that Cobaltite makes up itself when a database is used (to_database.rs:967-971). A made-up SQLCODE is a misleading result.
- With answers, an explicit FETCH answer is accepted (sql.rs:3047-3051).
- CLOSE of a closed cursor gives 0 with the database, because db.close does nothing. G 14-22 forbids it only under MODE=ANSI.
- After RELEASE (T0538) all of these are refused, even with an answer.

What the guide says:
- Fetching from a closed cursor is not allowed (G 5-11, E-10), but no error code is given.
- G 14-22 covers CLOSE under MODE=ANSI.
- No allowed source runs SQLLIB, so measured is impossible.

Make one rule:
- A registered point "statement on a closed cursor", covering every cause. Refuse at the default; unguaranteed gives what the old code gave, with a warning.
- Or a plain refusal, if the manual settles it.
- Ask the PM for a USQ code; the next free one is USQ077.

Also:
- Fix two wrong comments: the not_freed comment in sql.rs claims a cursor-variable FETCH is refused; the oracle.rs test comment says EXECUTE but the test uses OPEN C2.
- Add a positive AT test: a cursor at REMOTE is freed by AT REMOTE … RELEASE.

Done means:
- Each refusal is tested at its place, at the default and a non-default level, in run and Java.
- Docs in en/zh/ja.
- 0 warnings; commit only green.

## Time
- 2026-12-25 18:40 → 19:30 procobol-engineer (50 min)
- 2026-12-25 20:01 → 20:09 procobol-engineer (8 min)
- 2026-12-25 19:31 → 19:37 reviewer (6 min, review; not in actual_min)

## Log
- 2026-12-25 18:55 procobol-engineer: evidence: G 10.2 5-11, E-10 (no FETCH error), 14-22; Error Messages 19 154-2 / 21 158-2 SQL-02114 ("A CLOSEd cursor can be re-CLOSEd only when MODE={ORACLE|ANSI13}"); Precompilers 1.8 Table 6-4 (close an already CLOSEd cursor: ANSI -2114, ORACLE no error). So CLOSE again is settled (not a point); FETCH of a closed cursor and CLOSE of a never-opened one are USQ077.
- 2026-12-25 19:12 procobol-engineer: code done (sql.rs not_closed + Session.closed + closed_by_options; to_database.rs comment/INVALID_CURSOR; CobolSql.java notClosed/closed/closedByOptions; registry USQ077; Unspecified.java regenerated). EC2: check --workspace --tests 0 warnings; rules unspecified_sql 14/14, manual_pages 3/3; java unspecified 2/2; interp sql 200/200; java sql 229/229; description 57+13. Existing tests changed to USQ077 text: handles_of_pro_cobol, precompiler_options (MODE=ANSI COMMIT), cwh_sql99_rollback_closes_held_cursor. Commit 283ad1d17. progress 85 (Oracle run left).
- 2026-12-25 19:28 procobol-engineer: tools/oracle-test.sh (task slot, KEEP, JA16SJIS): description 70/70 + 13/13; cli oracle 27/27 (incl. statements_on_a_closed_cursor_usq077); oracle_sjis 8/8. Then added the NLS_LANG JAPANESE case (unguaranteed refusal, run + JDBC): rerun of that test 1/1; check -p cobaltite-cli --tests --features oracle 0 warnings. Commit b375e940d. progress 100.
- 2026-12-25 20:08 procobol-engineer: batch 270 red: input.rs pro_cobol_release_of_the_command_line expected the old "still open after ROLLBACK"; now expects USQ077 at default and the old text at USQ077=unguaranteed. cli input 48/48, check cli 0 warnings; no other cli/interp/testdata expectation found (grep). Commit see Result.
- 2026-12-25 19:36 reviewer: PASS (283ad1d17, b375e940d; read-only, nothing built). Manual reading confirmed in reference/: Error Messages 19 SQL-02114 cause (error with ANSI/ANSI14, re-CLOSE allowed with ORACLE/ANSI13); Precompilers 1.8 ch06 Table 6-4 (close an already CLOSEd cursor: -2114 ANSI, no error ORACLE). Each refusal reached at its place in cases.rs (run, and Java through include! in cobaltite-java/tests/sql.rs, not in NOT_YET): FETCH never opened / CLOSEd / failed OPEN / COMMIT / ROLLBACK and CLOSE never opened at default and measured with unspecified_text(level); ANSI never-opened CLOSE at default, measured, unguaranteed; NLS_LANG JAPANESE refusal in oracle.rs (run + JDBC); notice only after the NLS check. not_closed runs after logged_off/not_freed and before answers/from_database. Three changed tests: old texts were already refusals (needs an answer / no answer); now refused also with an answer: stricter, not weakened. Doubts, no fix required: (a) settled CLOSE after COMMIT no longer reaches db.close, so the driver statement stays until OPEN again or the end (bounded by the number of cursors); (b) a cursor CLOSEd before RELEASE is USQ077 after CONNECT while an open one is refused at every level (T0538): defensible, not uniform; (c) oracle.rs reaches the settled re-CLOSE with the database only at unguaranteed, where a never-opened CLOSE also gives 0, so that path with the database rests on answered() feeding database answers through the same Close arm (read, not tested); (d) the ANSI14 never-opened CLOSE refusal is not driven (same branch as ANSI). Merge: unspecified_sql.rs counts (48, SQL 26, last USQ077), sql.toml, Unspecified.java and the docs tables conflict with USQ076 (T0532): take the union and recount.

## Result
- Done: one rule for FETCH/CLOSE of a Pro*COBOL cursor that is not open, Rust and Java alike.
  - CLOSE of a cursor closed by CLOSE, COMMIT or ROLLBACK is settled, nothing sent: 0 with MODE=ORACLE/ANSI13, SQL-02114 (SQLSTATE 24000) with MODE=ANSI/ANSI14 (Error Messages 19 154-2, 21 158-2; G 14-22; Precompilers 1.8 Table 6-4). Session tracks cursors closed by CLOSE (`closed`, per context, forgotten by RELEASE).
  - USQ077 `unspecified.sql.closed-cursor-statement`: FETCH of a cursor not open (never opened, failed OPEN, CLOSE, COMMIT/ROLLBACK by options) and CLOSE of a never-opened one; refused before answers/database at default and measured; unguaranteed keeps the old behaviour (ORA-01001 made up with the database, refused for non-AMERICAN NLS_LANG; CLOSE 0; answers taken). CLOSE of a never-opened cursor with MODE=ANSI/ANSI14 is refused at every level.
  - Not the point: FETCH of a FOR UPDATE cursor ended by COMMIT (3-16, database/answer), cursors REQUEST BEGIN/END may have ended, RELEASE (T0538).
  - Comments fixed (not_freed, oracle.rs T0538 doc); positive AT REMOTE ... RELEASE test in cursors_and_statements_after_release_3_11_9_10.
- Commits: 283ad1d17, b375e940d, 1dc84b773 (t0552-closed-cursor).
- Tests: check --workspace --tests 0 warnings; rules unspecified_sql 14/14, manual_pages 3/3; java unspecified 2/2; interp sql 200/200; java sql 229/229; description 57+13; Oracle: description 70/70, cli oracle 27/27, oracle_sjis 8/8, USQ077 rerun 1/1.
- Docs: unspecified-behaviour, using/input/sql.md, evidence/sql.md, dialects/compatibility (en/zh/ja).
- Open: web search (Playwright) for the FETCH error code not done; local manuals 1.8 to 26 and Error Messages 19/21 searched.

## Notes for others
- 2026-12-25 17:47 pm: created from the T0538 review (made-up ORA-01001: misleading result, so high).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0552-closed-cursor. USQ077 free for it.
- 2026-12-25 19:30 procobol-engineer: (1) possible defect, not in my claims: `CONNECT :u IDENTIFIED BY :p AT db USING :s` (Pro*COBOL E-12) is refused in Pro*COBOL mode as "AT after FOR is of OpenESQL" (crates/cobaltite-ir/src/sql.rs of_open_esql: any atDatabase child), though to_database.rs connect_at parses it; my test uses `AT REMOTE CONNECT ...` instead. (2) OPEN of an open cursor with MODE=ANSI is still a plain refusal; Precompilers 1.8 Table 6-4 gives error -2117 (SQL-02117, Table 8-4 SQLSTATE 24000) for it. (3) unspecified_sql.rs counts (48 points, SQL 26, last USQ077) and the docs table will conflict with T0532 (USQ076) at merge: take the union.
- 2026-12-25 19:31 pm: commits verified; review dispatched. Outside items -> T0558, T0559; FETCH error-code web search -> T0547.
- 2026-12-25 19:36 pm: review PASS; ready-to-merge at b375e940d. Doubts (a) driver statement left open after settled CLOSE, (c) re-CLOSE with the database untested at the default level -> T0559.
- 2026-12-25 19:42 pm: in batch 270.
- 2026-12-25 20:00 pm: batch 270 red: input.rs::pro_cobol_release_of_the_command_line (2135) now gets USQ077 instead of the old "still open after ROLLBACK" text. Sent back; rerun batch with merge-1225s resolutions.
- 2026-12-25 20:03 pm: 1dc84b773 verified (input.rs expects USQ077 at default, old text at unguaranteed; grep for old texts clean); ready-to-merge; batch 270 rerun.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
