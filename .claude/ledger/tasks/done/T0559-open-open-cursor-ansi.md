---
id: T0559
title: "OPEN of an already open cursor under MODE=ANSI: SQL-02117 per Precompilers 1.8 Table 6-4"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 38
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0559-open-open-cursor
branch: t0559-open-open-cursor
depends: T0552
claims: Pro*COBOL OPEN of open cursor (description sql, Java CobolSql)
commits: [e17d57161, 8479b2257]
updated: 2026-12-25 21:05
---

## Brief

OPEN of a cursor already open under MODE=ANSI/ANSI14 is a plain refusal, but Precompilers 1.8 Table 6-4 gives SQL-02117 for it (check Error Messages 19/21 for SQL-02117 and the MODE=ORACLE behaviour too). Implement what the manuals give in run and Java, with tests per MODE value; if a MODE is not settled, keep it refused with the search recorded.

Done: tests naming the page, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed, never red.

## Time
- 2026-12-25 20:22 → 20:48 procobol-engineer (26 min)
- 2026-12-25 20:49 → 20:54 reviewer (5 min)
- 2026-12-25 21:05 → 21:07 reviewer (2 min, re-review)
- 2026-12-25 20:53 → 21:05 procobol-engineer (12 min)

## Log

- 2026-12-25 pm: created from T0552 "Notes for others" (tasks/T0552-closed-cursor-statements.md).

- 2026-12-25 20:30 procobol-engineer: evidence: Error Messages 19 154-3 / 21 158-3 SQL-02117 ("OPENed with MODE={ANSI|ANSI14|ANSI13}. An open cursor can be re-OPENed only when MODE=ORACLE"); Precompilers 1.8 Table 6-4 (open an already OPENed cursor: -2117 ANSI, no error ORACLE); G 10.2 14-22, 5-11, C-5; Table 8-4 on 8-24 (24000). Old code opened again with ANSI14/ANSI13 (wrong result) and refused ANSI.
- 2026-12-25 20:33 procobol-engineer: code: sql.rs Executing::opened_again (from not_closed, before answers/database) and closed_settled (review a: settled CLOSE of a COMMIT/ROLLBACK-closed cursor removes it from open, adds to closed, db.close of the driver statement); OPENED_AGAIN const; answered OPEN check now Pro*COBOL always reopens there. to_database.rs: only a helper cursor_name (cursor code, no bind sizing touched). Java CobolSql openedAgain/closedSettled/cursorName mirror. New refusal: OPEN with MODE=ANSI/ANSI14/ANSI13 of a cursor REQUEST BEGIN/END may have closed (every level). apps/cobaltite-cli/tests/oracle.rs: new test added after the T0552 one (outside my listed claims, needed for review note c).
- 2026-12-25 20:46 procobol-engineer: EC2: check touched crates and --workspace --tests 0 warnings; interp sql 210/210 (one fix: ANSI13 implies DECLARE_SECTION=YES, N moved into a Declare Section), java sql 238/239 then the failing one 3/3 after the fix; description 58+13; rules manual_pages 3/3; oracle-test.sh task slot KEEP=1: description 72+13, cli oracle 34/34 incl. open_of_an_open_cursor_and_close_of_a_closed_one_by_mode, oracle_sjis 8/8. Commit e17d57161. progress 100.

- 2026-12-25 20:54 reviewer: MUST-FIX (1 item) on e17d57161. Evidence checked and right: Precompilers 1.8 ch06 Table 6-4 (open an already OPENed cursor: -2117 V7/ANSI, no error ORACLE), Error Messages 19 SQL-02117 text and Cause naming ANSI|ANSI14|ANSI13, G 10.2 Table 8-4 on 8-24 (24000 lists SQL-02117). Code: opened_again/openedAgain equal (RELEASED guard, closed_by_options), after logged_off/not_freed and before answers/database; old answered check now unreachable for Pro*COBOL only; REQUEST refusal driven at its place at None and USQ=unguaranteed with empty output; Java via include of cases.rs (not in NOT_YET). Docs en/zh/ja agree, CJK spacing ok.
  - must-fix: the driver close in closed_settled and "nothing sent" for SQL-02117 with the database are untested; Result says the close is not observable, but COBALTITE_DATABASE_LOG / cobaltite.database.log (Logged, crates/cobaltite-description/src/sql/database.rs:668, logs ["close", cursor]) shows it, and other oracle.rs tests compare run and Java logs. Fix: in open_of_an_open_cursor_and_close_of_a_closed_one_by_mode pass a log to run and java_one_logged, assert a close of "<ctx> <src> C1" after the COMMIT and before the next open, no statement for the second OPEN under MODE=ANSI, and the two logs equal.
  - doubts (no fix required here): ended_by uses get_or_insert, so OPEN C1, REQUEST BEGIN, COMMIT, OPEN C1 under MODE=ANSI (CLOSE_ON_COMMIT=YES) is refused though COMMIT surely closed it (over-refusal, same pre-existing for CLOSE; follow-up); "cursor stays open where it was" after SQL-02117 is inferred, no page states it; REQUEST END and ANSI14/ANSI13 not driven for the new refusal (same branch); full java sql not rerun after the last test-data fix: low risk, only open_of_an_open_cursor_sql_02117_table_6_4 changed and it passed in both.

- 2026-12-25 21:04 procobol-engineer: review fixes: (1) Oracle test logs (COBALTITE_DATABASE_LOG / cobaltite.database.log) and checks the C1 sequence: MODE=ANSI nothing for the second OPEN or CLOSE again, close after commit before the next open; run and Java logs equal. (2) closes_cursors/closesCursors: with Pro*COBOL a COMMIT/ROLLBACK that closes by the options replaces REQUEST BEGIN/END (not RELEASE); test OPEN C1, REQUEST BEGIN, COMMIT, OPEN/CLOSE under ANSI. (3) REQUEST refusal with REQUEST BEGIN and END under ANSI, ANSI14, ANSI13 at default and unguaranteed (FOR UPDATE cursor). EC2: 0 warnings; interp sql 210/210; java sql 239/239; Oracle task slot: description 72+13, cli oracle 34/34, oracle_sjis 8/8. Commit 8479b2257.

- 2026-12-25 21:06 reviewer: re-review of 8479b2257: PASS. (1) oracle.rs logs run and Java: ANSI sequence has commit, close (settled), close, open, which fails without the driver close; nothing for the second OPEN or repeated CLOSE; ORACLE sequence exact; logs equal. (2) closes_cursors/closesCursors replace REQUEST BEGIN/END only by a Pro*COBOL COMMIT, ROLLBACK or DDL whose own rule closes the cursor (oracle is None for REQUEST BEGIN and SYNCPOINT, so they never replace; RELEASED kept); Rust and Java equal. Against the manual: ANSI all without WITH HOLD (Table 14-1 CLOSE_ON_COMMIT=YES, 14-11; Precompilers 1.8 Table 6-4 "all explicit"), ORACLE FOR UPDATE/CURRENT OF only (3-10, 14-11), ANSI13 stays open across ROLLBACK (3-12), ROLLBACK of WITH HOLD with CWH_SQL99 (11.2). Whether REQUEST BEGIN replaced the connection or not, the cursor is closed after such a COMMIT, so settling is right. (3) REQUEST BEGIN and END refused under ANSI, ANSI14, ANSI13 at None and USQ=unguaranteed with empty output; ORACLE opens.
  - doubt (follow-up, not this task): ANSI14 without CLOSE_ON_COMMIT. 3-10, 3-12 and 14-11 say all explicit cursors close, Table 14-1 says CLOSE_ON_COMMIT=NO. The code treats COMMIT as a certain close there (T0552 settled CLOSE -2114, now OPEN and the replacement too), but the comment of Session::closes_cursors (sql.rs:414-421) still says ANSI14 marks what "may be closed". Record the decision in docs/evidence/sql.md and fix the comment, or refuse.

## Result
- Done: OPEN of an open Pro*COBOL cursor: MODE=ORACLE opens it again; MODE=ANSI, ANSI14, ANSI13 end with SQL-02117 (SQLCODE -2117, SQLSTATE 24000, SQLERRMC text of Error Messages) before answers/database, cursor stays open where it was. OPEN with those modes of a cursor REQUEST BEGIN/END may have closed: refused at every level. Settled CLOSE after COMMIT/ROLLBACK closes the driver statement and the cursor counts as CLOSEd (a). Oracle test of re-CLOSE/re-OPEN at the default level, MODE=ORACLE and ANSI, run + JDBC (c). ANSI14 never-opened CLOSE refusal driven at three levels (d). Run and Java alike (cases.rs is included by java tests).
- Commits: e17d57161, 8479b2257 (t0559-open-open-cursor).
- Tests: see Log 20:46.
- Docs: using/input/sql.md (OPEN and CLOSE rows), dialects/compatibility (new bullet), evidence/sql.md (en/zh/ja).
- Open: oracle.rs edit is outside the listed claims (new test only).

## Notes for others
- 2026-12-25 19:36 pm: add from T0552 review: (a) a settled CLOSE after COMMIT no longer calls db.close, so the driver statement stays open until next OPEN/end: close it; (c) add an Oracle test of the settled re-CLOSE with the database at the default level under MODE=ORACLE (0) and MODE=ANSI (SQL-02114); (d) drive the never-opened CLOSE refusal under MODE=ANSI14 too.
- 2026-12-25 20:21 pm: dispatched from main 5b64b76ce (batch 270 merged; load-based fill).
- 2026-12-25 20:48 pm: e17d57161 verified; review dispatched. Full java sql not rerun after the last test fix: the batch covers it.
- 2026-12-25 20:53 pm: review must-fix (database-log test of driver close and of nothing sent) plus the over-refusal (later certain close replaces REQUEST BEGIN/END) and REQUEST END/ANSI14/ANSI13 coverage sent back to author.
- 2026-12-25 21:05 pm: 8479b2257 verified; re-review sent to af0bded04c5c5c18b.
- 2026-12-25 21:07 pm: re-review PASS; ready-to-merge at 8479b2257. ANSI14 CLOSE_ON_COMMIT doubt -> T0574.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
