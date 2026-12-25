---
id: T0554
title: "OpenESQL: does the MySQL implicit-commit check cover T0511's SET CONNECTION and scrolling-cursor paths?"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 7
progress: 100
started: 2026-12-25 19:06
finished: 2026-12-25 19:11
updated: 2026-12-25 19:37
commits: [9504a23a5, 2fdaafe2f]
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0539-openesql-cursors
branch: t0539-openesql-cursors
depends:
claims: crates/cobaltite-description OpenESQL ODBC paths (to_odbc.rs, odbc.rs), Java equivalent
---

## Brief

From the batch 267 merge (merge-tester note). T0521 made a MySQL definition statement count as committing on its own. That check was written before T0511 added SET CONNECTION and the scrolling-cursor paths. Both merged in batch 267 (main 1b7641b8d). They compile and pass together, but nobody has checked whether the new paths should also run the commit check.

Check every new path in run and Java:
- If a path should run the check, make it run the check, with a test.
- If not, write down why, with the page.

Done means:
- Tests at each place.
- Docs in en/zh/ja if behaviour changes.
- 0 warnings; commit only green.

## Time
- 2026-12-25 19:06 → 19:11 runtime-engineer (5 min; share of the session 18:40-19:14)
- 2026-12-25 19:23 → 19:37 runtime-engineer (2 min; share of the session, see T0539)

## Log
- 2026-12-25 19:11 runtime-engineer: checked each new path in run: SET CONNECTION (sends nothing to the server, not in MySQL 15.3.3; check follows the current connection), OPEN of a scrolling cursor (query, touch -> may have changed rows), FETCH by SQLFetchScroll (no statement), positioned UPDATE/DELETE of T0539 (goes through written(): commit_allowed + after_written at the cursor's connection). No code change needed. Test mysql_definitions_on_the_paths_of_cursors_and_connections_usq055 (odbc interp 28/28), java NOT_YET +1 (not_yet 1/1). Java: ODBC kinds refused before running (T0514). Commit 9504a23a5.

- 2026-12-25 19:22 reviewer: CHANGES REQUIRED: the test name has no 'odbc', so tools/odbc-test.sh (filter 'odbc') never runs it and plain runs skip it; rename it (and the Java NOT_YET entry). The check on the new paths is right. Details in T0539 log.
- 2026-12-25 19:37 runtime-engineer: test renamed mysql_definitions_through_odbc_on_cursor_and_connection_paths_usq055 (and Java NOT_YET), tables CBL_ODBC_MS/MSI/MU, positioned case on a TEMPORARY table (a committed table broke definitions_commit_with_mysql); runs under tools/odbc-test.sh: interp 29/29. Commit 2fdaafe2f (with T0539 fixes).

## Result
Commit 9504a23a5 on t0539-openesql-cursors (after T0539 83ddd4481). No behaviour change: the T0521 check already covers the new paths; pinned by mysql_definitions_on_the_paths_of_cursors_and_connections_usq055 (SET CONNECTION: a definition at C2 runs while DEFAULT has changes, refused back at DEFAULT; scrolling OPEN: refused as "may have changed rows"; positioned UPDATE while C2 is current: C2 definition runs, DEFAULT refused "after changes"). Basis: MySQL 8.4 Reference Manual 15.3.3 ("in the current session"), SET CONNECTION yfj1742952516683, UPDATE (Positioned) bmh1742952517431. Docs en/zh/ja openesql.md (MySQL sub-bullet). Tests: odbc interp 28/28, java not_yet 1/1, manual_pages 3/3, check 0 warnings. Java: refuses ODBC kinds before running (NOT_YET, T0514).

## Notes for others
- 2026-12-25 18:38 pm: created from the batch 267 merge note.
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0539-openesql-cursors. One agent: T0539, T0545, T0554 in order.
- 2026-12-25 19:14 pm: verified 83ddd4481/9504a23a5; review dispatched.
- 2026-12-25 19:22 pm: review CHANGES REQUIRED (5 must-fix + attribute read-back, SQL Server RO default); sent to author.
- 2026-12-25 19:37 pm: 2fdaafe2f verified; re-review sent. Browser search for the 5 refusals follows in T0547 (refusing is the safe side).
- 2026-12-25 19:39 pm: re-review: read-back refusal untested (pure fn + unit test) + nits; sent to author.
- 2026-12-25 19:43 pm: 60c2d2c1a verified; re-review sent.
- 2026-12-25 19:44 pm: re-review PASS; ready-to-merge at 60c2d2c1a.
- 2026-12-25 20:03 pm: added to batch 270 rerun.
- 2026-12-25 20:20 pm: merged in batch 270 (main 5b64b76ce).
