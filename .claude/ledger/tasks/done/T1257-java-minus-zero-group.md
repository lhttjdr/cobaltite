---
id: T1257
title: "Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign"
short: "Java：组的初值带负零时丢掉负号"
state: merged
priority: high
size: S
estimate_h: 3
depends: [T0614]
claims: []
batch: 305
branch: t1257-code
worktree: koopa-rs-t1257-code
actual_min: 303
progress: 99
commits: [e4c661a90, 99ec5466e, 0fe593559, fd3a8495b, 64545822c, 06daf8e6e, ee46a2e8d]
updated: 2026-12-31 13:05
---

## Brief

On main with plain --dialect MF: Java shows '    0' where run stops at UAR022 (row HIT-199, defect). Which readers of such bytes in Java do the same (MOVE, DISPLAY, compare, by group, REDEFINES, file)?

## Time

- 2026-12-30 22:47 → 2026-12-31 00:14 java-engineer (87 min)
- 2026-12-31 01:32 → 02:37 java-engineer (65 min)
- 2026-12-31 02:58 → 04:19 java-engineer (81 min)
- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:03 → 2026-12-30 21:13 java-engineer (70 min, code of T1257, then T1258, in one session)

## Log

- 2026-12-30 18:39: study: two roots. assigned.rs:122 (field by its value loses the sign; also `000000+` for `000000-` without an edited item) and areas.rs:301 (group with an unused REDEFINES in it loses a VALUE that is no number, MF, IBM, GC). Not cured by 302/303. 1 h, one slice with T1258. Decision D1. studies/T1257.md, selfcheck/T1257-points.md, T1257-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/shared-storage.md "Java: which numbers need the bytes of their VALUE", SHS-141 to 145, HIT-200 to 204; programs selfcheck/T1257-programs.txt, results of today selfcheck/T1257-logs. Two commits, the lost data first. For the code: the lines `told` and `control` of selfcheck/T1257-design.tsv.
- 2026-12-30 20:00: round 2: P12 to P14: third case, a redefinition longer than the first description (SHS-146 to 150), found and bounded by 747 programs x 3 dialects, no fourth; three commits for the code, 1.5 h.
- 2026-12-30 20:44: code, cases, tables, design, guide (en, zh, ja) written; three commits e4c661a90, 99ec5466e, 0fe593559 on edba63e37, the lost data first. Nothing of the new code has run. Here: docs tests ok (design_cases 5, docs_contents 3, manual_pages 3), precheck commit and text ok, all 55 new cases by `run` of the binary of main as they have it but the two which have to differ (selfcheck/T1257-logs/cases-by-run.log). Two points for the review: the exception for spaces asks for the value of run.data-without-value (DEFAULTBYTE"0" at level 01: page and run X"00", Java of main spaces), and holds for level 77 too.
- 2026-12-30 21:13: compiled in the pool on 61760c673, no warning: runtime, java, cli with their tests (selfcheck/T1257-logs/compile.log). Handed over to the review by reading; no test has run.
- 2026-12-30 21:20: PAUSED in the correction of review round 1 (P15 to P17, B1; T1258 P18). Studied, nothing changed yet: worktree clean at 0258b820a (the join is in), no pool run under way, tests never run.
  - P15, P16, areas.rs declare_area: take the storage behind `end` always; then, for a record of data (no parent, no file, not reached), put `first_value.byte(|b| b)` there if the rule is one byte. Not over a VALUE of the longer description: GC+MF, GC+RM and RM take one (tried: run has zz, Java of main spaces), so leave out `all_occurrences(i, 0)` of each item with a VALUE whose record has the same `first_of`.
  - Test behind_the_first_description: DEFAULTBYTE 0, 64 (X"4040") and 65, level 77, GC+MF by with_rules and Rules::load(["GC","GC+MF"]), and GC+MF with VALUE zz behind, as run. RM is not translated (SIGN"EBCDIC"), GC+ACU refuses DISPLAY. SHS-150, design/shared-storage.md and the guide say it by the value of the rule.
  - P17: the guide (en, zh, ja) names who is affected for each of the three cases. B1: HIT-204 cites Enterprise COBOL 6.4 Language Reference p. 240 and Programming Guide p. 53 (zone C positive, D negative; read).
  - Then: controls.patch and T1257-code.tsv to the new condition, one commit for each task, compile and `selfcheck/T1257-logs/pool.sh tests`, submit both. Scratch: ~/.cobaltite/scratch-1230/T1257 (its scripts still name the old folder in /tmp).

- 2026-12-30 23:04: correction after code review round 1 in fd3a8495b: default byte of the rule (DEFAULTBYTE 0/64/65, GC+MF) behind a record of data, bytes of a VALUE in the same storage stay, guide names who is affected for the three cases (en, zh, ja), HIT-204 cites Enterprise COBOL 6.4 Language Reference p. 240 and Programming Guide p. 53; T1258 in c346b8d95. Pool tests started; controls.patch and T1257-code.tsv updated; matrices got the missing dimensions (value of run.data-without-value for T1257, RECORD CONTAINS range for T1258).

- 2026-12-30 23:59: pool.sh tests run started on i-0289543a77e35582e; base reds seen (HIT-196b T0614; 6 file_cases base; arithmetic guide ADD CORRESPONDING base; all cobaltite-java tests failing at base Cobol.java:307 javac 21 -Werror; SQL tests hang 60 s each without Oracle) and the run was stopped in the local wrapper after 60 min; the machine disappeared afterwards. Log: selfcheck/T1257-logs/tests-base-reds.log.
- 2026-12-31 00:14: the new test fixed: a VALUE in a redefinition is refused by the semantics of Micro Focus (HRLHLHPDF40K, HRLHLHPDF40R), so the VALUE-behind case is only GC+MF (commit 64545822c); behind-valued-mf removed; SHS-150 row, matrix and T1257-code.tsv updated.
- 2026-12-31 01:32: resumed on new machine i-0bdd70cc7698a390e (seed c0ba18f03); targeted tests with the T1221 Cobol.java:307 lock fix temporarily applied for the Java tests (reverted before precheck): shared_storage_cases 1 ok (67.8 s); hitachi 9 cases ok; file_cases 38 ok of 65 selected cases FILES-1300..1323 incl. 1322/1323; data_cases guide 1 ok; arithmetic guide 1 ok; runtime 301+2+7 ok; starting_values 9 ok (behind_the_first_description_hrcdrhcdir2l incl. DEFAULTBYTE 64/65, GC+MF, VALUE behind, other VALUE); files_and_calls short record 1 ok. Logs: selfcheck/T1257-logs/tests.log (also in T1258-logs/tests.log).
- 2026-12-31 02:09: controls (MUT 1..16) red as expected except MUT=12 (is_text) green: a line file with a cut has smallest < record.size, so the condition only says what holds anyway; log selfcheck/T1257-logs/controls.log. Precheck (edba63e37) started: commit, text, check, clippy, rules ok; results FAILED by the 331 base results and message changes of the trial base; tests running.

- 2026-12-31 03:46: code review round 2 returned (cause: a condition needs its own case and its control; the guide names the rule, not a dialect). Fixed in 06daf8e6e: guide row and intro name run.sign-of-zero (Micro Focus by default; HIT-204), qualified page sentence for start unknown/reached; tests behind_a_record_which_a_subscript_reaches (NOBOUND, MUT=17) and behind_a_parameter_of_the_first_program_stays_spaces (MUT=18); LOWBEHIND pins ZERO; has_value_everywhere (VALUE FROM not reachable: MF refuses VALUE in redefinition, GC+MF no table VALUES FROM); matrices to full columns; cause line. Tests: shared_storage_cases ok 44.2 s; hitachi 9 cases ok; file_cases 38 ok of 66 selected FILES-1300..1324; data/arithmetic guides ok; runtime 301+2+7 ok; starting_values 11 ok; files_and_calls short ok (tests.log). Controls MUT 1..18 all red now (incl. MUT=12 by FILES-1324; MUT 17/18 red). Precheck 06daf8e6e against 64545822c: commit/text/check/clippy/rules ok; tests only base reds (Cobol.java:307 T1221: 13 passed 8 failed in java lib+starting_values; precheck crates did not list cobaltite-cli .txt); log precheck-base-reds.log (old edba log in precheck-edba-base-reds.log).

- 2026-12-31 04:09: code review round 3 returned (1): has_value_everywhere regressed a reachable rule-file program; fixed in ee46a2e8d by item.value.is_some(), test behind-value-from (extends IBM, [types] table-values = true, abcdzz) inside behind_the_first_description; design/shared-storage.md and code.tsv corrected (rule file sets types.table-values on any dialect and run.data-without-value anywhere); (2) SHS-150 now names behind_a_record_which_a_subscript_reaches and behind_a_parameter_of_the_first_program_stays_spaces; matrix row added; second cause line added. T1258 wording: printer files are organization Print (LINAGE, REPORT, WRITE ... ADVANCING). Tests on ee46a2e8d: starting_values 11 ok (incl. behind-value-from), shared_storage_cases 1 ok, file_cases 38 ok of 66 selected cases; other title tests on 06daf8e6e unchanged (tests.log). Controls MUT 1..18 all red (controls.log). Precheck ee46a2e8d against 06daf8e6e (precheck-base-reds.log): commit, text, check, clippy, rules ok; tests only base reds Cobol.java:307 (13 passed 8 failed lib+starting_values).

- 2026-12-31 04:19: unit loop on ee46a2e8d: tests.log green (starting_values 11, shared_storage_cases 1, file_cases 38 / 66 selected FILES-1300..1324, hitachi 9, data/arithmetic guides, runtime 301+2+7, files_and_calls short 1; logs T1257-logs/tests.log and distinct T1258-logs/tests.log); controls 1..18 all red (T1257-logs/controls.log, copied to T1258-logs/controls.log); precheck ee46a2e8d against 06daf8e6e ok except base red Cobol.java:307 (precheck-base-reds.log). Fixed T1257-code.tsv valid line tag for behind-value-from (ee46a2e8d). Unit submitted.

## Result

Corrections after code review round 1 (P15, P16, P17, B1), branch t1257-code on edba63e37:
- fd3a8495b: the byte behind a record of data is the byte of `run.data-without-value` (spaces for Micro Focus, RM/COBOL, GC+MF, GC+ACU, GC+RM; the byte of DEFAULTBYTE incl. 0/64/65; X"00" for IBM and GC), not a space check; bytes of a VALUE in the same storage stay; `valued` scan by first_of. Guide (en, zh, ja) names who is affected for each of the three cases and says the rule by its value; SHS-150, design/shared-storage.md, compatibility row updated; HIT-204 cites Enterprise COBOL 6.4 Language Reference p. 240 and Programming Guide p. 53.
- 64545822c: the test with a VALUE behind a redefines is GC+MF only, as Micro Focus refuses a VALUE in a redefinition (HRLHLHPDF40K, HRLHLHPDF40R); SHS-150, matrix and T1257-code.tsv updated.
- Tests in the pool (selfcheck/T1257-logs/tests.log, i-0bdd70cc7698a390e, seed c0ba18f03; base red Cobol.java:307 of T1221 fixed temporarily for the Java tests and reverted before precheck): shared_storage_cases 1 ok (67.8 s); hitachi 9 cases ok; file_cases 38 tests ok of 65 selected cases FILES-1300..1323; data_cases guide 1 ok; arithmetic guide 1 ok; cobaltite-runtime 301+2+7 ok; starting_values 9 ok (behind_the_first_description_hrcdrhcdir2l: DEFAULTBYTE 0/64/65, level 77, GC+MF spaces, VALUE behind in GC+MF, other VALUE); files_and_calls short record 1 ok. One skip: `a_read_only_file_system` (no unshare permission on the pool machine).
- Controls (controls.patch, MUT 1..16): all red as T1257-code.tsv names, except MUT=12 (is_text), which is T1258's condition and holds anyway (smallest < record.size with a cut); log controls.log. T1258-code.tsv notes it.
- Precheck edba63e37 (precheck-base-reds.log): commit, text, check, clippy, rules ok; results FAILED by the 331 base results/messages of the trial base (none run by this change; no Changed-results line needed); tests FAILED only by base reds: arithmetic ADD CORRESPONDING (T1143), file_cases 6 cases (FILES-1160/1161/1165/1242/1208, CHK-126b), data_cases (1 base red), every cobaltite-java binary that compiles Cobol.java with -Werror (T1221, Cobol.java:307), cobaltite-java --lib names test; none from T1257/T1258.
- Full `pool.sh tests` on i-0289543a77e35582e was stopped after 60 min (SQL tests hang 60 s each without Oracle; base reds; log tests-base-reds.log); the new machine run was split as above.
- Affected: only translated programs again; docs/using/other-results.md "The first value of a group in Java", old and new. Run, compiled programs: none so far (SHS-150 defect stays).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
