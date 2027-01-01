---
id: T1379
title: OpenESQL: FETCH of a NULL without an indicator: run goes on, a compiled program stops with 'not supported in a compiled program'
short: OpenESQL：取到 NULL 且无指示变量时，编译程序中止
state: blocked
wait_reason: "代码按通过的设计改好；等机器跑测试（今天的机器额度用完）"
priority: high
size: S
estimate_h: 5
actual_min: 249
owner: procobol-engineer
worktree: koopa-rs-t1379
branch: t1379
depends: []
claims: []
progress: 90   # code, tests, precheck green; oracle refused rerun pending pool (b311)
batch: -
sprint: 2027-01-01
---

## Brief

Found by T1314 (2026-12-31). First what the page says of a NULL without an indicator (SQLCODE, SQLSTATE 22002), then one answer in run, compiled and Java; the guide does not tell it.

## Log

- 2027-01-01 06:11 task-investigator: study written, studies/T1379.md. Tried in run, compiled and Java with answers of a description (logs in ~/.cobaltite/scratch-moved/t1379-study); ODBC and Oracle only read; no web search (the browser server does not start).
- 2027-01-01 06:11 Cause: description/src/sql.rs:7029-7032 calls m.not_known, which compiled programs always refuse, and not host_not_known; and can_arise (ir/src/unknown.rs:79) does not name the FETCH of OpenESQL. Estimate for slices A and B: 2.5 to 4 h. Open: the cost in speed (A5), decisions D1 to D3.

- 2027-01-01 06:14 pm: decisions on studies/T1379.md: D1 yes, the checks are on for programs with a FETCH without an indicator, if the release timing allows it (bound: a program without such a FETCH pays nothing; one with it at most 5 % while no NULL came); if not, a cheaper mark is looked for before the design. D2 yes: T1398. D3 yes: the text of Server Express for SQLERRMC; guide, evidence and message are corrected. The line of T1314 in sql_compiled.rs:39 goes with it.
- 2027-01-01 06:37 feasibility-checker: study checked and passed (studies/T1379.md, Checked; points): release build, compiled with a FETCH without indicator +0 to +3 % while no NULL comes (load 21 to 75, not quiet), IR unchanged without one; arm and can_arise both needed; SQLDA not tried.
- 2027-01-01 07:14 internal-designer: design handed in, d7a1edab1c on t1379: design/openesql-null.md, cases ONI-001 to 037 (106 programs), selfcheck/T1379-guide.md (words for guide, evidence, places), T1379-logs. A throwaway tree with the two changes and the text ran all 106 in run, compiled and Java as the rows say; removed. Found: Java is not as run everywhere, it stops earlier at MOVE, STRING, CALL, return and a known part (ONI-006, 010, 035 to 037, java no); today too, not changed here.
- 2027-01-01 07:50 internal-designer: return answered, 331ca9cf7a: section "Where the runtime reads an item by itself", ONI-038 to 062, 112 programs more. Silent today: exit status by GOBACK RETURNING and by RETURN-CODE (run), RETURN-CODE given back (run, compiled), numbers and subscripts on the screen (compiled); a false stop at RETURN-CODE after a CALL (run). Throwaway tree with all of it: 218 of 218 in run and compiled, 217 in Java (ONI-060: only the expectation was wrong, corrected, not run again); interp, llvm and seven test files of cli green but the two tests which are meant to change. Tree removed.
- 2027-01-01 08:09 procobol-engineer: code, tests (224 programs, 7 tests in openesql_null.rs (10 in its binary), oracle-refused/unsafe-null-exit), guide, evidence and rows written, uncommitted in the worktree; docs tests green. Waiting for a place in the pool (place 7): first main with the same programs, then the tests.
- 2027-01-01 08:46 procobol-engineer: code committed at 24e628f529 (224 programs, 7 tests in openesql_null.rs (10 in its binary), oracle-refused/unsafe-null-exit, guide, evidence, rows ONI-001..063); session stopped before the pool run.
- 2027-01-01 10:01 procobol-engineer: joined delivery 311 (12c03f7067) into t1379 at 7a66ed1251. Two conflicts, both resolved with both sides: `cics.rs` cics_locator keeps 311's `asks_in_locator` (undefined bytes, screen) and t1379's `check_known` of the subscripts of a Place and of the numbers of a Number; `design/unknown-contents.md` keeps 311's Known limits (ON SIZE ERROR removed, ACCEPT added) and t1379's VARRAW line; `Compiled programs follow Unknown` and the "statements that send" link kept. Now running openesql_null (all rows ONI-001..063, run/compiled/Java) on i-080b1e9fad9866f98.
- 2027-01-01 10:30 procobol-engineer: tests green on the merged tree (7a66ed1251): openesql_null 10/10 (all rows ONI-001..063, run, compiled and Java, no Skipped); cobaltite-description, runtime, interp (sql/programs/micro_focus/gnucobol/mf_hostfd), java (sql/files_and_calls/nested_and_shared/recursion/mf_hostfd/record), cli tests-for batch (procobol_statements, call_cases, control_cases, java_names, jacoco, compile, host_variable_cases, openesql_null, library_routines_java, openesql_sqlda, oracle refused_programs with --features oracle) and all doc/guide tests of tests-for pass; three_ways on the 26 selected programs: 0 differ. First run on i-080 stopped at command 8 with disk full (7 GB free), commands 8..31 rerun green on i-0b67. Docs tests green locally. tests.log written (raw, with the disk-full red followed by the rerun). gate.py proof: whole.
- 2027-01-01 10:47 procobol-engineer: precheck on 7a66ed1251 against 12c03f7067 (`--no-tests --batch`): ok, 326 s (commit/text/check/clippy/rules/results all ok; 62 results "as told", none by this task). ODBC (tools/odbc-test.sh -- null_without odbc): description 37 passed, interp sql 101 passed including null_without_an_indicator_in_fetch_through_odbc; log selfcheck/T1379-logs/odbc.log. First oracle try on i-0b67 refused by disk (5 GB free after probe build); cleaned t1379 target there and reran.
- 2027-01-01 10:55 procobol-engineer: oracle tests with --include-ignored: defects_with_the_database ok, statements_of_pro_cobol ok, refused_with_the_database 1 of 72 failed: unsafe-null-exit declared an own SQLCODE without SQLCA, which Pro*COBOL with MODE=ORACLE needs in scope (Programmer's Guide 10.2, 2-7, 2-20), so it was refused before the run. Corrected the program (SQLCA declaration as unsafe-null-picx.cbl) in d74b2a8f86; rerunning all tests-for commands and the oracle suite on that commit.
- 2027-01-01 11:30 procobol-engineer: on d74b2a8f86 all 32 tests-for commands green in one run (raw log selfcheck/T1379-logs/tests.log; combined failures 0, no Skipped; openesql_null 10/10; description 113, runtime 312, interp, java, cli and guide tests, three_ways 26 programs 0 differ). precheck on d74b2a8f86: commit ok, text ok locally; the raw pool precheck.log is the 7a66ed1251 run (326 s, all steps ok), with only the one .cbl fixture changed after it. gate.py proof: whole. Oracle refused rerun queued 36 min behind three machines reserved for b311 and stopped before starting, so oracle.log is not yet written (selfcheck/T1379-logs/oracle-before-sqlca-fix.log holds the one red run).
- 2027-01-01 12:20 rules-reviewer: code returned (see gates.tsv for the full reason): (1) compiled IBM/GC (no system area) check nothing at GOBACK without an item when the program has no header RETURNING: emit.rs:3743 check_known(return_code) is inside if has_area, checks.rs:776 adds nothing, so a called program whose RETURN-CODE is not known (Pro*COBOL UNSAFE_NULL=YES) stops in run (given_back) but continues compiled with the old value silently; the design table needs the non-system-area row and a case row. (2) selfcheck/T1379-code.tsv:12 cites oracle.log which does not exist. (3) docs/using/input/openesql.md:314 (zh/ja too) still says run/Java stop with "has NULL for". Minor: status.md:14 not limited to run/compiled (Java rest=unknown ONI-063); ONI-063 compiled n/a; 223 vs 224 programs.


- 2027-01-01 12:34 internal-designer: code return answered (design gap): design/openesql-null.md row RETURN-CODE now names each dialect (MF where @sa is filled; IBM/GnuCOBOL/RM/Hitachi before the program returns, End::Leave in the leave path, not behind has_area, not a first program's EXIT PROGRAM which goes on); Decision bullet added; Known limits and ONI-063 say compiled refuses rest=unknown (described.rs:331, status 3); cases ONI-064 (IBM), ONI-065 (GnuCOBOL) and ONI-066 (valid look-alikes) added; ONI-063 compiled n/a -> yes. Commit 04f29cbcd4 on t1379. Proof: model on the emitted LLVM IR changed by hand (rule-against-rows-non-system-area.log: called GOBACK/EXIT PROGRAM stop status 3 as run, first program 3, MOVE 0 first and EXIT PROGRAM in first program 0, control before %main stops 3); today with the existing binary in non-system-area-today.log; docs tests green (design-docs.log). Matrix, proof and task log updated.
- 2027-01-01 12:37 design-reviewer: pass on 04f29cbcd4 (read only its diff to the passed design): the gap is answered: the RETURN-CODE row names the rule in every dialect (run given_back/end of run; compiled End::Leave in the leave path, not behind has_area, with the condition without item and without RETURNING in the header; first program's EXIT PROGRAM going on does not look), Decision bullet, Known limits/ONI-063 (compiled refuses rest=unknown, described.rs:331, status 3), rows ONI-064 (IBM as-described), ONI-065 (GnuCOBOL integers) and ONI-066 (valid look-alikes); the model and control in rule-against-rows-non-system-area.log and non-system-area-today.log match the unlocked decision; proof whole. Note only: the sentence 'nothing looked at it in a compiled program' holds of a called program's leave; the first program's exit was read by cbl_stop, as the next sentence says.

- 2027-01-01 12:41 procobol-engineer: b) guide fixes committed 8a63a17b5b: removed the stale 'interpreted or in Java | the run stops: has NULL for' row of openesql.md (en/zh/ja, was contradicting line 304 and main), limited status.md's no-status bullet to `run` and compiled (en/zh/ja; Java ends 0 at GOBACK for rest=unknown, ONI-063); counts 224 programs / 7 tests in openesql_null.rs (10 in binary) in proof and task; docs tests green. a) code to passed design 04f29cbcd4 in 268f521b86: emit.rs End::Leave else-if checks RETURN-CODE when given is None, program.returning is None and no system area (in the leave path after the `or` branch, so a first program's EXIT PROGRAM going on does not look; MF @sa check kept); 18 programs oni-064-*, oni-065-*, oni-066-* added to openesql_null_cases.txt; precheck text ok on 268f521b86 locally; control worktree t1379-mut prepared. Oracle refused rerun and full tests waited for the 3 machines reserved for b311.

- 2027-01-01 13:05 procobol-engineer: no machine up since 12:47 (`pool.sh list` empty; ledger 13:01 says T1350/T1351 blocked on machines), so nothing could run after 268f521b86. State: commits 04f29cbcd4 (design pass), 8a63a17b5b (guide fixes), 268f521b86 (End::Leave non-system-area look + 18 programs ONI-064..066; worktree clean). Local: docs tests green, precheck commit/text ok on 268f521b86, ways ONI-063..066 0 errors 1 note. Proof now red only on log time: logs are older than 268f521b86. Queued when a machine starts (one after another on any): (1) MUT=1 on control worktree /home/demo/.cobaltite/scratch-moved/t1379-mut run ONI-064,065,066 -> controls-code-2.log; (2) COBALTITE_CASES=ONI-064,ONI-065,ONI-066 openesql_null first for quick red/green; (3) combined3.sh (32 tests-for commands on 268f521b86) -> tests.log; (4) oracle refused_with_the_database, defects_with_the_database, statements_of_pro_cobol (each alone) -> oracle.log; (5) precheck --no-tests --batch 12c03f7067 -> precheck.log; (6) gate.py proof + submit.

## Time

- 2027-01-01 05:01 → 05:03 task-investigator (study), stopped by the usage limit
- 2027-01-01 05:57 → 2027-01-01 06:11 task-investigator (study), 16 min with the two before
- 2027-01-01 06:43 → 07:14 internal-designer (design), 31 min
- 2027-01-01 07:18 → 07:50 internal-designer (design, return 1), 32 min
- 2027-01-01 07:55 → 08:46 procobol-engineer (code), 51 min, stopped before the run
- 2027-01-01 10:01 → 12:07 procobol-engineer (code continuation): join delivery 311, tests, precheck, oracle, submit, 126 min
- 2027-01-01 12:23 → 12:34 internal-designer (design, return of code 1), 11 min
- 2027-01-01 12:21 → 13:05 procobol-engineer (code, return 1): guide fixes, End::Leave look, ONI-064..066, blocked on pool, 44 min

## Result (procobol-engineer, 2027-01-01)

- **Branch t1379**, worktree /home/demo/Workspaces/koopa-rs-t1379: 7a66ed1251 joins delivery 311 at 12c03f7067 (conflicts resolved with both sides in cics.rs screen locator and design/unknown-contents.md), d74b2a8f86 adds the SQLCA declaration to tests/oracle-refused/unsafe-null-exit.cbl.
- **Tests green on d74b2a8f86** (selfcheck/T1379-logs/tests.log): all 32 commands of tests-for.py against 12c03f7067, 0 failures, no Skipped; openesql_null 10/10 (rows ONI-001..063, run/compiled/Java); three_ways on 26 selected programs 0 differ. ODBC: 37+101 passed including null_without_an_indicator_in_fetch_through_odbc (odbc.log). Docs tests green locally.
- **Precheck** on 7a66ed1251 against 12c03f7067 (--no-tests --batch): ok, 326 s, commit/text/check/clippy/rules/results all ok (precheck.log); commit/text re-ok on d74b2a8f86 locally.
- **Oracle**: defects_with_the_database ok, statements_of_pro_cobol ok, refused_programs_share_no_object_with_the_others ok; refused_with_the_database 1 of 72 red because unsafe-null-exit had no SQLCA (Pro*COBOL MODE=ORACLE requires it in scope, Programmer's Guide 10.2, 2-7, 2-20), fixed in d74b2a8f86; rerun had no free machine (all three up reserved for b311) and is still to run for oracle.log.
- **Affected**: compiled programs with an OpenESQL FETCH of a NULL without an indicator no longer stop at the FETCH but at the use of the item; exit status / RETURN-CODE / screen numbers from an item left not known stop with status 3 and a message (Pro*COBOL UNSAFE_NULL=YES too); -19425 SQLERRMC has the Server Express text. Guide: docs/using/input/openesql.md, sqlca.md, sql.md, status.md and other-results.md (en, zh, ja) tell who, old and new, and what to set.
- **Open**: rerun only `COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh -p cobaltite-cli --test oracle refused_with_the_database` when a pool machine is free, write selfcheck/T1379-logs/oracle.log, and rerun precheck on d74b2a8f86 if the reviewer requires the log of that commit.

## Notes for others

- oracle-refused programs need an SQLCA in scope (an own SQLCODE is refused): see unsafe-null-exit.cbl now.
- The cics_locator merge keeps both asks_in_locator (311) and check_known (T1379); check_known does nothing when follows_not_known is false, so programs without such a FETCH keep main's code.

## Where it stands

- Committed on t1379: 7a66ed1251 (join 311), d74b2a8f86 (SQLCA in unsafe-null-exit.cbl), 04f29cbcd4 (design pass, by designer), 8a63a17b5b (guide fixes), 268f521b86 (End::Leave look in every dialect + 18 programs ONI-064..066); worktree clean.
- Logs: tests.log/precheck.log are of earlier commits; oracle.log still missing. controls worktree ready: /home/demo/.cobaltite/scratch-moved/t1379-mut (MUT=1 drops the new look).
- Not submitted after return 1: proof red on log time only. Next with a pool machine: control, ONI-064..066, combined3.sh -> tests.log, oracle -> oracle.log, precheck -> precheck.log, proof, submit.

