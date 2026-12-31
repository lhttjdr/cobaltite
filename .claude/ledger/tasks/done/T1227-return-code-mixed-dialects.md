---
id: T1227
title: "run panics when a GC program calls an IBM one, or the reverse (RETURN-CODE length, interp lib.rs:1796)"
short: "GC 程序调用 IBM 程序时 run 崩溃"
state: merged
priority: high
size: S
estimate_h: 2.5
actual_min: 110
depends: []
claims: []
batch: 305
branch: t1227-calls
worktree: /home/demo/Workspaces/koopa-rs-t1227-calls
commits: [eaf94b798, 259f40149, f7ef776ae, 781988f27]
progress: 90
updated: 2026-12-31 13:05
---

## Brief

Found by T0702. Table: each pair of dialects, run, compiled, Java; and Java's null error when a GC program opens a relative file that an MF program of the run has open.

## Affected

What the guide has to tell (calls.md, other-results.md; en, zh, ja).

| Programs | Way | Old | New | What to do |
| --- | --- | --- | --- | --- |
| IBM calls GnuCOBOL or ISO 1985, and back; GnuCOBOL or ISO 1985 calls RM/COBOL | run | crash when the called program comes back, also if nobody names RETURN-CODE | goes on, RETURN-CODE has the number | nothing |
| the same pairs of IBM (with DYNAM) | compiled | 1792 for 7, 102N for -5; an IBM caller also had two bytes of WORKING-STORAGE overwritten | the number, nothing overwritten | compile all programs of the run again; look at data which such a run wrote |
| two programs with another `byte-order` by a rule file | run, compiled | 117440512 for 7 | 7 | compile again |
| IBM calls a program that gives more than 9999 or less than -9999 | Java | 70007, no value of S9(4) | 7, the first digits are lost, as with `run` | translate again; give numbers of up to four digits |
| Micro Focus calls GnuCOBOL or ISO 1985 | Java | ran, 7 | stops at the CALL: the size of the system area of B is not known, as `run` and compiled programs do | no way executes this pair: compile both with one dialect |
| Micro Focus calls IBM | Java | stopped, RTNCODE-SIZE | stops with the words of `run` | as above |
| GnuCOBOL or ISO 1985 calls, without RETURNING, a program whose header has RETURNING with an item of another size than 4 bytes now (a group with OCCURS DEPENDING ON counts with the length it has when the program comes back) | run | crash | stops when the program comes back: B has RETURNING in its header, and is called without it, with the length now | RETURNING in the CALL, with a numeric item described as that of the header, or PIC 9 of its length for digits as characters |
| the same where the item has 4 bytes now (also a group with OCCURS DEPENDING ON), and all of them compiled | run, compiled | runs | as before (the values are the second part) | nothing |
| GnuCOBOL or ISO 1985 calls, with RETURNING in the CALL or without it, and IBM calls without RETURNING, a program of Micro Focus which gives 7 with GOBACK GIVING or EXIT PROGRAM GIVING | Java | runs; RETURN-CODE of the caller stays as it was, and the item after RETURNING gets the RETURN-CODE of the called program (0), without a message | the same: not yet, told in the guide | write MOVE 7 TO RETURN-CODE and GOBACK in the called program instead of GOBACK GIVING 7 |

Not affected: programs of one dialect; GnuCOBOL and ISO 1985 with each other; a called program of Micro Focus but for the line on Java.

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:12 → 2026-12-30 21:11 runtime-engineer (59 min, about 35 of them waiting for the local queue)
- 2026-12-30 21:14 → 2026-12-30 21:20 runtime-engineer (6 min, round 2 of the code, paused)
- 2026-12-30 22:46 → 22:57 runtime-engineer (11 min, round 2 resumed after the pause)
- 2026-12-30 23:10 → 23:18 runtime-engineer (8 min, round 3 after the return of code round 2)
- 2026-12-30 23:19 → 23:43 runtime-engineer (24 min, unit loop)
- 2026-12-30 23:52 → 23:54 runtime-engineer (2 min, unit return: ISO 1985 case)

## Log

- 2026-12-30 18:39: study: also compiled programs give a wrong number (1792 for 7) and write 4 bytes into 2 (IBM with DYNAM). lib.rs:1832, emit.rs:4703, calls.rs:2419. The null error of Java is cured by T0702 (batch 303). 2 h. Decisions D1 to D3. studies/T1227.md, selfcheck/T1227-points.md, T1227-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/calls.md step 2, CALLS-1740 to 1749; programs selfcheck/T1227-programs.txt, results of today selfcheck/T1227-logs. CALLS-1748 (byte order) and 1749 (header with RETURNING) are beyond the study: same copy of bytes. For the code: the lines `told` and `control` of selfcheck/T1227-design.tsv.
- 2026-12-30 19:26 PM: yes to CALLS-1749 (stop with the remedy RETURNING in the CALL); the MF case with S9(9) COMP-5 which gives 7 today is told in Affected.
- 2026-12-30 19:30 PM: the yes to CALLS-1749 is taken back: no stop at the CALL; RETURN-CODE is unknown where the sides do not agree, and the stop is where it is looked at.
- 2026-12-30 20:00: round 2: P14 to P18: CALLS-1749 no longer stops a program which runs; "Affected" above; the header with RETURNING is cut off as a second part (studies/T1227.md, section 10, about 4 h, decision on the status of the run). First part 2 h.
- 2026-12-30 20:01 PM: second part is T1275; status at the end of the run: the called program's RETURN-CODE, with a warning, in all ways.
- 2026-12-30 20:12 runtime-engineer: code started in koopa-rs-t1227-calls (88eeb9a61).
- 2026-12-30 21:11 runtime-engineer: eaf94b798 in t1227-calls (base 88eeb9a61). cargo check of cli, ir, interp, llvm, java with tests in the pool: 0 warnings. Docs tests 11 of 11, precheck commit and text ok. No test of the new code has run: they wait for the review ("Pool commands"). Progress 70: code, tests, docs done, the run is left.
- 2026-12-30 21:11 runtime-engineer: my folder in the scratchpad was gone at 21:01, not deleted by me; nothing needed was in it.
- 2026-12-30 21:20 runtime-engineer: PAUSED (user's wish), round 2 after the return of eaf94b798. State stays running.
  - Done, UNCOMMITTED in koopa-rs-t1227-calls (14 files): P19 `refused_returning_item` gets `given.len()`; P20 "not yet" for Java with the remedy in calls.md, compatibility README, java.md (en, zh, ja) and design/calls.md; 7 new cases (58 in all) in rows CALLS-1749, 1755 and the new defect row CALLS-1766.
  - Tried with the program of before: the 7 cases (selfcheck/T1227-logs/cases-before-round2.log); the remedy MOVE 7 TO RETURN-CODE and GOBACK gives 7 in all three ways for callers GC and IBM.
  - Not done: this round is not compiled, no docs test since the change, no test of the new code has ever run.
  - Next: lines in T1227-matrix.tsv (length of now: 2 and 4 bytes; GOBACK GIVING), "Affected" (4 bytes means the length of now) and T1227-code.tsv for P19, P20; local-run.sh docs; cargo check in the pool; commit; precheck text with base eaf94b798; `gate.py submit T1227 code`. After the second reading: "Pool commands".
  - For the PM: CALLS-1766 is not in row-ids.md; I took it as no worktree has it. Please register or change it.
- 2026-12-30 22:49 runtime-engineer: resumed: Affected, selfcheck/T1227-matrix.tsv and selfcheck/T1227-code.tsv get the lines for P19 and P20; then local-run.sh docs, pool cargo check, commit, precheck base eaf94b798.
- 2026-12-30 22:56 runtime-engineer: 259f40149 in t1227-calls (on eaf94b798): P19 and P20 corrected. local-run.sh docs 11 of 11; pool cargo check --workspace --tests 0 warnings (T1227-logs/check.log); precheck 259f40149 against eaf94b798: commit ok, text ok (T1227-logs/precheck-text.log). No test of the new code has run: it waits for the code review. Progress 78: code, cases, docs, matrix and proof are done; the run is left.
- 2026-12-30 23:17 runtime-engineer: return of code round 2 (P21, P22, P23). P21 corrected in T1227-code.tsv and tried by a trial with item.size (T1227-logs/control-p19.log: CALLS-1749-odo panic in copy_from_slice 2 into 4; CALLS-1755-odo stop with "R has 8 bytes"). P22 cases calls-1766-rem-gc and -rem-ibm for MOVE 7 TO RETURN-CODE and GOBACK with 7 in all three ways. P23 the RETURNING form: cases calls-1766-ret and -ret-iso, row CALLS-1766, matrix lines, calls.md, java.md, design/calls.md (en, zh, ja). f7ef776ae in t1227-calls; local-run.sh docs 11 of 11; precheck f7ef776ae against 259f40149 commit ok, text ok; pool call_cases (mixed_dialects_cases 62 cases and the guide test): 2 passed, 0 failed, 0 skipped (T1227-logs/tests.log). Progress 82: code and cases done; "Pool commands" 2 to 4 wait for the code review pass.
- 2026-12-30 23:19 runtime-engineer: code round 3 passed by the reviewer (by reading: P21, P22, P23 answered). Unit loop: "Pool commands" 2 and 3 in one run, then precheck.sh 88eeb9a61.
- 2026-12-30 23:43 runtime-engineer: precheck f7ef776ae against 88eeb9a61 (T1227-logs/precheck-base-reds.log, 384 s): commit, text, check, clippy, rules (46 of 46) ok; results FAILED only by the 331 untold programs of the batch 302 trial base (2 told before this branch, none new from T1227); tests FAILED only on base reds: call_cases 44 passed 2 failed (contained_cases CALLS-1537, own_part_cases OWP-036), cobaltite-ir --lib when::tests::the_first_receiver_with_a_turn (base T1125), cobaltite-java --lib names::tests::the_runtime_uses_these_of_java_lang (Cobol.java Runtime, base). Our mixed_dialects_cases (62 cases), the guide test and policy_of_file passed in the precheck; tests.log has them green with no Skipped. Same base reds as T1188, T1190 and T1269 reported; nothing red belongs to T1227, so no commit. Unit handed over.
- 2026-12-30 23:54 runtime-engineer: unit return (fault code): row CALLS-1766 and Affected said ISO 1985 calls without RETURNING, but the case was missing. Added calls-1766-iso (ISO:1985 calls MF, GOBACK GIVING 7; run and compiled 7, java wrong) and its matrix line; 781988f27 in t1227-calls. Pool: call_cases mixed_dialects_cases (63 cases in three ways) and the guide test 2 passed, 0 failed, no Skipped; design_cases 5 passed, 0 failed (T1227-logs/tests.log). Code submitted at the gate (proof whole); the gate refused `submit T1227 unit` while code is returned: unit can be submitted after the code pass.
- 2026-12-30 23:56 runtime-engineer: code pass on 781988f27 recorded by rules-reviewer; unit submitted at the gate (unit=submitted, 1 return of unit: the ISO 1985 case, corrected).

## Pool commands

For the first run, after the code review. `R=/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh`, `W=/home/demo/Workspaces/koopa-rs-t1227-calls`, one after the other.

1. The rows and the guide (62 cases in three ways; no `Skipped` may be there; run on f7ef776ae, T1227-logs/tests.log):
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --nocapture mixed_dialects_cases the_guide_on_return_code_of_another_dialect'`
2. Tests which share the changed places (programs of two dialects, all CALLs of Micro Focus, IBM and GnuCOBOL):
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test policy_of_file external_file_of_two_dialects -- --nocapture; cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- --nocapture; cargo test --locked --no-fail-fast -p cobaltite-cli --test library_routines programs_of_two_dialects; cargo test --locked --no-fail-fast -p cobaltite-cli --test two_runs dialects; cargo test --locked --no-fail-fast -p cobaltite-java --test mixed_sources'`
3. The readers of the case files and of the guide pages:
   `$R any $W 'cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways selection; cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases the_guide_on_other_results; cargo test --locked --no-fail-fast -p cobaltite-cli --test hitachi_cases; cargo test --locked --no-fail-fast -p cobaltite-cli --test address_beside_parameters'`
4. Once, with everything committed, the base being the commit of the designs:
   `$R any $W 'tools/dev/precheck.sh 88eeb9a61'`

One case alone: `COBALTITE_CASES=CALLS-1740 cargo test --locked -p cobaltite-cli --test call_cases -- --exact mixed_dialects_cases`.

## Result

- Code eaf94b798: `is_same_number`, `refused_returning_item`, `check_return_codes` in cobaltite-ir; `leave`, `call_program` (LLVM), `call_one` (Java).
- Tests: `mixed_dialects_cases` (51 cases, CALLS-1740 to 1753, 1755, 1756), `the_guide_on_return_code_of_another_dialect`; `policy_of_file.rs` had a CALL of Micro Focus to GnuCOBOL in Java with status 0 and expects the stop now.
- Before the change 51 cases with the older program: selfcheck/T1227-logs/cases-before.log.
- For T1275: the cases of CALLS-1749, 1753, 1755 have the marks `wrong` for what is not yet right; they turn red when it is done.
- Round 2 (259f40149): P19 `refused_returning_item` compares and prints `given.len()`; CALLS-1749 and CALLS-1755 with a group of OCCURS DEPENDING ON (2 and 4 bytes now, IBM and MF). P20 "Not yet in Java" for GOBACK GIVING and EXIT PROGRAM GIVING of Micro Focus with the remedy, in calls.md, compatibility README and java.md (en, zh, ja), design/calls.md and defect row CALLS-1766 with three cases. 58 cases in all; check 0 warnings; docs 11 of 11; precheck commit and text ok; tests wait for the code review.
- Round 3 (f7ef776ae): P21, P22, P23. P21 control tested by a trial (T1227-logs/control-p19.log): with item.size, CALLS-1749-odo panic in copy_from_slice (2 into 4) and CALLS-1755-odo stop with "R has 8 bytes". P22 cases calls-1766-rem-gc and -rem-ibm for the remedy MOVE 7 TO RETURN-CODE and GOBACK with 7 in all three ways. P23 the RETURNING form of the Java gap: cases calls-1766-ret and -ret-iso, row CALLS-1766, matrix, calls.md en zh ja, java.md and design/calls.md. 62 cases in all; docs 11 of 11; precheck f7ef776ae against 259f40149 commit ok, text ok.
- Round 4 (781988f27): unit return fault: calls-1766-iso (ISO 1985 calls MF without RETURNING, GOBACK GIVING 7; run/compiled 7, java wrong) and its matrix line; 63 cases in all. Pool: call_cases mixed_dialects_cases (63 cases) and the guide test 2 passed, 0 failed; design_cases 5 passed, 0 failed (T1227-logs/tests.log).
- Unit (f7ef776ae): pool call_cases `mixed_dialects_cases` (62 cases in three ways: run, compiled, Java) and `the_guide_on_return_code_of_another_dialect`: 2 passed, 0 failed, no Skipped (T1227-logs/tests.log); they also pass inside the whole call_cases binary in precheck. Pool commands 2 and 3 (T1227-logs/suites-base-reds.log): policy_of_file 1/1, library_routines programs_of_two_dialects 1/1, arithmetic_cases the_guide_on_other_results 1/1, address_beside_parameters 7/7 green; call_cases 12/14, two_runs 49/51, mixed_sources 4/9, three_ways selection 3/4, hitachi_cases 7/8 red only on base reds of 88eeb9a61 (list under Notes for others, same as T1188/T1190/T1269). precheck f7ef776ae against 88eeb9a61 (T1227-logs/precheck-base-reds.log): commit, text, check, clippy, rules 46/46 ok; results (331 untold base programs) and tests red only on base reds; nothing red from T1227; no commit.

## Notes for others

- Java defect of main, told in row CALLS-1766 (defect, not corrected here): a caller of GnuCOBOL or ISO 1985 of a program of Micro Focus which gives 7 with `GOBACK GIVING 7` or `EXIT PROGRAM GIVING 7` keeps its `RETURN-CODE`, and the item after `RETURNING` gets the `RETURN-CODE` of the called program (0); `run` and compiled programs give 7. crates/cobaltite-java/src/calls.rs, `call_one`: `area` is only for callers of Micro Focus, and the line which sets returnCode leaves out programs which give (`!gives`).
- To look at: GC calls Micro Focus with RETURNING X, X `S9(4) COMP-5` and the item of the header `S9(4) COMP`: 1792 for 7 with `run`, without a word; the same for S9(9). Described alike it is right, as the new message asks for.
- crates/cobaltite-java/src/calls.rs is shared with T1257, T1258 and T1188 (same base).
- Base reds of 88eeb9a61 seen by the unit commands, none from T1227 (T1227-logs/suites-base-reds.log, precheck-base-reds.log): T1203/T1215 CALLS-1537 contained_cases java right now, write yes); T1242 OWP-036 length_of_part splits a reference modification at the first colon of a nested one); T0702/T1209 two_runs: a_hard_link_to_write_beside_another_reader expects (data) for G assigned to hard, every_pair_of_opens_in_one_run indexed-longer I and I gives 39 where all read; T1221 Cobol.java:307 javac -Werror; T1213 debugging_lines_cases.txt parsed as a three_ways table; T0614 HIT-196b (fixed on t0614-hitachi-run df449f273); cobaltite-ir --lib when::tests::the_first_receiver_with_a_turn; cobaltite-java --lib names::tests::the_runtime_uses_these_of_java_lang; 331 untold run results of the batch 302 trial base. Same as T1188/T1190/T1269.
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
