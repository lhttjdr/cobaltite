---
id: T0577
title: "OpenESQL SQL{CALL P(:NAMES)} with kind=postgresql and no connection ends Ok(0) with no -19701 and no refusal"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 20
progress: 100
state: merged
worktree: ../koopa-rs-t0577-openesql-call
branch: t0577-openesql-call
depends: T0512 T0576
commits: [f70663c5d, b76b67f6b]
started: 2026-12-26 02:42
finished: 2026-12-26 03:05
updated: 2026-12-26 03:05
claims: OpenESQL CALL path (cobaltite-description sql/odbc, to_odbc.rs, cobaltite-interp sql), docs/using/input/openesql.md; not CobolDatabase.java (T0605); new points from USQ091
---

## Brief

From T0512 (tasks/T0512-openesql-host-tables-types.md, Result "Open"/Notes). Seen but not investigated by T0512. A statement without a connection must give the documented error (-19701 or the page's code) or be refused; find why CALL with host tables slips through, fix at the source, test. Tests naming the page; Java equal to run or refusing "not yet" before running; docs en/zh/ja (openesql.md, compatibility README).

## Time
- 2026-12-26 02:42 → 02:55 runtime-engineer (13 min)
- 2026-12-26 02:58 → 03:05 runtime-engineer (7 min)

## Log
- 2026-12-26 02:58 runtime-engineer: review fixes started.
- 2026-12-26 03:05 runtime-engineer: b76b67f6b committed, tests green (Result, round 1), target/tmp removed.

- 2026-12-25 pm: created from the T0512 report.
- 2026-12-26 02:42 runtime-engineer: started; box registered 02:46.
- 2026-12-26 02:45 runtime-engineer: probe of 53 statements without a connection. The reported Ok(0) does not reproduce as a silent success: every statement which ended Ok(0) had set SQLCODE -19701, seen only with DISPLAY SQLCODE. CALL with host tables is now refused as "not yet" before the connection is looked at (host-table check of T0512 and later).
- 2026-12-26 02:47 runtime-engineer: real defects found in the same place: DISCONNECT gave -19701, SET OPTION/SET :h = CURRENT CONNECTION/SET TRACELEVEL/GET DIAGNOSTICS/GET HENV/BIND CONNECTION gave -19701 though their pages need no connection.
- 2026-12-26 02:55 runtime-engineer: committed f70663c5d; tests below green; target/tmp removed. Progress 100 by the steps of the brief.

## Result
Cause: no hole in CALL. T0512 most likely saw the documented -19701 in a program which did not display SQLCODE (inferred: its program is not kept).
Changed (to_odbc.rs):
- Host tables not done yet (CALL): -19701 without a connection (hqm1742952528237), refused as before with one.
- DISCONNECT without a connection: -19702 as CONNECT RESET (iij1742952484981); its text is USQ059, both levels tested.
- SET OPTION (zao1742952516965), SET of a host variable (dvh1742952516867, NONE without a connection), SET TRACELEVEL (dkf1742952517148), GET DIAGNOSTICS (ykl1742952515265), GET HENV (tmr1742952515452), BIND CONNECTION (oyt1742952487615): refused "not yet" with and without a connection, no more -19701.
No new point (USQ091 stays free). EXECUTE PROCEDURE and EXEC P are "not understood" before running; EXECSP with tables is refused by the lowering.
Tests: check --workspace --tests and with --features odbc 0 warnings; interp sql 230/230; description 64 + 13; java sql 259/259 (2 new names in NOT_YET, T0514); rules manual_pages 3, unspecified_sql and docs_contents 3 + 17; odbc-test.sh 16/16 + 40/40 with PostgreSQL.
Docs: using/input/openesql.md, unspecified-behaviour.md (USQ059), en/zh/ja. Compatibility table: no claim changes.
Review round 1 (b76b67f6b): (1) EXECUTE, DESCRIBE and OPEN of a statement which is not prepared are -19701 without a connection (sql.rs `unconnected`), also after CONNECT RESET; hqm1742952528237 settles it, as -19701 names the case and -19514 is a bare text, so no USQ091. (2) SET :h is refused only for CURRENT CONNECTION, CURRENT DATABASE, OPTION; CURRENT TIMESTAMP and :Q are -19701. (3) wording softened for SET TRACELEVEL, GET HENV, BIND CONNECTION; all six tested with a connection.
Tests of round 1: check --workspace --tests and --features odbc 0 warnings; interp sql 230/230; description 64 + 13; java sql 259/259; rules 3 + 3 + 17; odbc-test.sh 16/16 + 40/40.

## Notes for others
- 2026-12-25 22:15 pm: T0512 used USQ081–USQ088; next free USQ089 (T0575 keeps USQ080).
- 2026-12-26 01:22 pm: note (T0580): host tables in CALL through ODBC wait on this task (CALL through ODBC is refused as a whole).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0577-openesql-call); estimate now 0.7 h.
- 2026-12-26 02:56 pm: f70663c5d verified; review dispatched.

## Review

- 2026-12-26 02:58 rules-reviewer: f70663c5d MUST-FIX (2).
  1. EXECUTE after a failed PREPARE (crates/cobaltite-description/src/sql.rs:2261 -> :2983; pinned at crates/cobaltite-interp/tests/sql/cases.rs:8872-8874): without a connection PREPARE S1 gives -19701, then EXECUTE S1 stops the run with "the statement S1 is not prepared" (prepared() before the connection check). DESCRIBE and OPEN of a cursor for S1 (:2269) the same, untested. hqm1742952528237: -19701 is "attempting to execute an Embedded SQL statement before a CONNECT has executed successfully"; -19514 is "Cursor is not prepared". Check the connection first, -19701 for all three; else register USQ091. As it is, openesql.md "-19701 is for every statement which needs a connection" (en/zh/ja) and cases.rs:8832 "whatever it is" are false.
  2. to_odbc.rs without_connection, first arm takes any "SET :": kind=db2, SET :TS = CURRENT TIMESTAMP or SET :NAME = :V got -19701 before and are now refused as needing no connection. dvh1742952516867 covers only CURRENT CONNECTION, CURRENT DATABASE and OPTION. Limit the arm; test another expression (-19701) and SET :h OPTION.
  Doubts: "need no connection by their pages" is too strong for SET TRACELEVEL, GET HENV, BIND CONNECTION (pages silent) and the GET DIAGNOSTICS quote is about the SQLCA; with a connection only SET OPTION and SET :h are tested; SET OPTION LOGINTIME before CONNECT is the page's example -> T0624.
- 2026-12-26 02:58 pm: sent back to the author.
- 2026-12-26 03:05 pm: b76b67f6b verified; re-review dispatched.
- 2026-12-26 03:06 rules-reviewer: b76b67f6b PASS. pm: ready-to-merge (batch 278).
- 2026-12-26 03:24 pm: merged in batch 278 (main 5c52be314).
