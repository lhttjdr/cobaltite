---
id: T1188
title: "Java: STRING and UNSTRING use an operand when the statement comes to it"
short: "Java：STRING/UNSTRING 过早取用操作数而误停"
state: merged
priority: high
size: M
estimate_h: 4.5
depends: [T1127]
claims:
  - crates/cobaltite-java/src/strings.rs
  - crates/cobaltite-java/src/missing.rs
  - crates/cobaltite-java/tests/looks.rs
  - apps/cobaltite-cli/tests/string_turn_cases.txt
batch: 305
branch: t1188-java
worktree: koopa-rs-t1188-java
progress: 95
updated: 2026-12-31 13:05
actual_min: 206
commits: [cb7d294b5, 798837589, 15f83f3dc, 312bc4afc, 584511a56, 79987bb04]
---

## Brief

studies/found-2026-12-30.md section 2, No. 2, with the assumption of G4 (section 4).

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:30 → 2026-12-30 20:55 java-engineer (85 min, about 45 of them waiting for a place of local-run.sh)
- 2026-12-30 21:05 → 2026-12-30 21:19 java-engineer (14 min) (return of the code, round 1)
- 2026-12-30 22:48 → 2026-12-31 00:04 java-engineer (76 min, returns 1 to 3)
- 2026-12-31 00:05 → 00:15 java-engineer (10 min, return 4 wording; session restarted)
- 2026-12-31 01:31 → 01:52 java-engineer (21 min, unit loop)

## Log

- 2026-12-30 18:39: study: 174 of 501 cells stop in Java, MF, IBM, GC; one question too narrow (missing.rs:309, 316), five users in strings.rs; T1125 does not cure it. 3 slices, 4.5 h. Decisions D1, D2. studies/T1188.md, selfcheck/T1188-points.md, T1188-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/string-subscripts.md "An operand which is not there", CALLS-1720 to 1732; programs selfcheck/T1188-programs.txt, results of today selfcheck/T1188-logs. One slice, 3 h; TALLYING IN and functions with a wrong argument are beyond the study. For the code: the lines `told` and `control` of selfcheck/T1188-design.tsv.

- 2026-12-30 20:02: code, tests, docs written from the design (progress 70: all but review, compile in the pool and unit test). 101 programs of string_turn_cases.txt are as written with run of main (selfcheck/T1188-logs/run-of-main.log). selfcheck/T1188-code.tsv; five cells of the matrix corrected, 11 lines added.
- 2026-12-30 20:02: three things the design does not say, met while coding: see "For the reviewer".

- 2026-12-30 20:55: committed as 798837589. local-run.sh check cobaltite-java and cobaltite-cli with their tests: no warning (selfcheck/T1188-logs/check.log). It ended with 1 for a fault of the base, isAlphanumeric twice in CobolSql.java: 6fa19ec44 picked as cb7d294b5, the Java runtime compiles. docs_contents, manual_pages, design_cases: 11 passed. Text part of the precheck clean; its other parts, and every Java program, wait for the pool.

- 2026-12-30 21:08: round 2: P16 the target asks place_can_fail (1727 n, o); P17 design :48 and the matrix; B1 told in the guide, CALLS-1730 b with two programs of which Java is `stops`, no new id taken; B2 the delimiter first in `late` (1727 p). 111 programs right with run of main; remedies of the guide tried in run and Java (r1 to r3). Pool run begun.

- 2026-12-30 21:19: PAUSED (user's wish). Where it stands:
  - Written, NOT committed, in koopa-rs-t1188-java: P16, P17, B1, B2 (strings.rs, string_turn_cases.txt with 111 programs, call_cases.rs, calls.tsv, string-subscripts.md of design and guide en zh ja). Not compiled by itself before the pool; proof is whole.
  - Pool run goes on by itself: ~/.cobaltite/scratch-moved/T1188/round2/pool.sh, the six test commands above one after the other; logs run1.log to run6.log there, `all.done` at the end.
  - run1 (cobaltite-java) is red for the base, not for this change: javac -Xlint:all -Werror, Cobol.java:307 "[try] auto-closeable resource lock is never referenced", from c7cfff39e (trial merge of T1221). No other worktree searched has a correction. So run1 says nothing about this change yet; every test of cobaltite-java on this base is red.
  - Next: read run2 to run6; PM: who corrects Cobol.java:307 (T1221); then run1 again, commit, precheck.sh 4bc073078, gate submit for the reviewer.

- 2026-12-30 22:57 java-engineer: run2 to run4 green (call_cases 3 tests, file_cases 8/1442, string_subscripts 16, strings_cases 5, strings_dialects 17). run5 red in the base's T1125 trial work only: 3 stale differences.tsv lines of looks.rs::the_guide (main-style GUIDE programs retired when 3020ed8b0 rewrote the_guide), and looks.rs::unknown_bytes_change_nothing_else #6fcee379 MF / #4a5a5f19 GC, both compiled and Java, which is its ADD 1 TO K E(5 / J) ON SIZE ERROR program run without description by three_ways; the 112 string_turn_cases and our looks tests in the selection had no finding. run6 red in the base's T1143 trial work: arithmetic_cases the_guide_on_numbers m.cbl refuses ADD CORRESPONDING ... ON SIZE ERROR in Java (program has no STRING or UNSTRING). Later run5 on the selection showed the same 7 findings.
- 2026-12-30 23:04 java-engineer: run1 with T1221's lock fix in Cobol.java applied to the worktree only (reverted after): 7 of 9 test binaries green (first_without_parameters 21, filled_binaries 17, programs 40, micro_focus 166, gnucobol 26, pointers 45, refused_when_run 20); looks 16 passed 3 failed and files_and_calls 44 passed 1 failed, all four in base T1125 trial tests (operands_which_are_found_once LOOK9, the_guide LOOK3 CALL NOSUCH ON EXCEPTION, unknown_bytes LOOK0 ADD E(5/J), EXTERNAL file with ADVANCING in files_and_calls); our string_does_not_come_to_a_subscript_while_bytes_are_not_known and string_waits_for_what_can_end_the_run pass. javac -encoding UTF-8 -Xlint:all -Werror of the runtime copy with the lock fix: exit 0.
- 2026-12-30 23:09 java-engineer: B2 order made conditional on run.string-subscripts (once: delimiter first; in turn: item first, as interp strings.rs first and body); case calls-1727-p-gc added (run measured: a subscript of E is 0), row CALLS-1727 p extended, design sentence qualified. call_cases string_turn_cases and three_ways of string_turn_cases.txt: 112 of 112 programs compiled and in Java, 0 differ. Committed 15f83f3dc. Precheck against 4bc073078 started.
- 2026-12-30 23:25 java-engineer: matrix row for two functions in turn added (CALLS-1727 p GC); code round 2 submitted at the gate; proof whole.
- 2026-12-31 00:08 java-engineer: return 4 binding: other-results.md and design/string-subscripts.md say the eager-check shapes are such as (en/ja; zh already 例如); committed 79987bb04. Code review passed round 4.
- 2026-12-31 01:52 java-engineer: precheck 79987bb04 against 4bc073078: commit/text/check/clippy/rules ok; tests FAILED (997 s) only base reds (CLI 58/5 base T1125/T1143/T1213, java lib looks 9/20 base Cobol.java:307/names Runtime); logs selfcheck/T1188-logs/precheck-base-reds.log, suites-base-reds.log, run1-partial-base-reds.log. Unit submitted at the gate (tests.log green 3+2+16+5+17+1, three_ways 118/118).
- 2026-12-31 01:43 java-engineer: unit loop on 79987bb04. Pool commands 2-5 (narrow) green: call_cases table_and_cases/string_turn_cases/shared_storage_cases 3/3, file_cases 8 CHK 2/2, string_subscripts 16/16, strings_cases 5/5, strings_dialects 17/17, three_ways string_turn_cases 118/118 0 differ (selfcheck/T1188-logs/tests.log). Commands 5 (broad selection) and 6 (arithmetic_cases the_guide_on) red only base T1125/T1143 reds (suites-base-reds.log); command 1 java suite base red Cobol.java:307 javac -Werror (T1221 not in branch; run1-partial-base-reds.log, earlier run1-base-reds.log with temp fix shows 7/9 binaries and looks 16/19 green). docs/rules/text green.
- 2026-12-31 00:04 java-engineer: return 3 fixed and committed as 584511a56: not-yet says STRING only and where Java checks eagerly (delimiter behind overflow, TRIM with POINTER not in target), names item or result of function, UNSTRING and STRING DELIMITED BY SIZE with unknown items go on; calls.md three kinds; other-results.md :96/:1408/:1514, compatibility :1250, string-subscripts.md :167 en zh ja; design and row 1730 aligned; cases calls-1730-size-mf, -unstring-mf status 0, calls-1730-function-upper-mf java stops with the result of the function is used...; guide test pins new sentences; code.tsv labels fixed. Pool: call_cases string_turn_cases 1/1, three_ways 118/118 0 differ; local docs/rules green; precheck text green.
- 2026-12-30 23:50 java-engineer: return 2 fixed and committed as 312bc4afc: P1 the guide pages calls.md, other-results.md (:96 table, :1408, :1514) and the compatibility row :1250 tell the Java stop for characters not known in en, zh, ja; remedy now IF P > 0 (pinned in call_cases); P2 remedies as cases calls-1730-remedy-value-mf, -if-mf, -delimited-mf; binding 3 design sentence says functions which can end the run; binding 4 proof lines corrected. Pool: call_cases string_turn_cases 1/1, string_subscripts the_guide 1/1, three_ways string_turn_cases 115/115 compiled and Java 0 differ; local docs and rules green; precheck text green.
- 2026-12-30 23:16 java-engineer: precheck 15f83f3dc against 4bc073078: commit, text, check, clippy, rules ok; tests FAILED (364 s), every failure outside T1188: cobaltite-java --lib names::tests::the_runtime_uses_these_of_java_lang (Runtime in the runtime, base) and looks 19 tests fail on base Cobol.java:307 javac -Werror before running; cobaltite-cli call_cases contained_cases (CALLS-1537 base), own_part_cases (OWP-036 base), three_ways selection::programs_of_the_case_tables and no_other_program_of_the_tests_has_text_before_it (debugging_lines base) and three_ways sample (3 stale T1125 the_guide hashes). Our string_turn_cases, shared_storage_cases, table_and_cases, call_cases and string_subscripts (16/16) passed; results_of_run and marks_change_nothing passed. Logs: selfcheck/T1188-logs/precheck-base-reds.log, cli-tests-base-reds.log, java-lib-base-red.log, run1-base-reds.log.

## For the reviewer: where the code does more than the design, or stops short of it

1. **Target of STRING, POINTER 0** (done, CALLS-1727 l, m): on the path "at its turn" Java never looked at the target when no sender comes, so `STRING E(K) INTO A(9:1) POINTER 0` went on where run stops. On main this is so for parameters of the first program only (found-while-coding.log, tgt.cbl); the wider question would have made it a wrong result for all. The target is asked first now.
2. **Counter of TALLYING** (done, CALLS-1724): the rule of the design ("only where the POINTER is in the text") cannot be asked by the size of the sender, as FUNCTION TRIM gives less. `pieces.count() > 0` asks it, for the full counter too, which stopped there on main (full.cbl).
3. **Sum of the lengths** (done, CALLS-1720): a figurative constant is 2 bytes in a national target, and [MF] a part of a LINKAGE item can be longer than the item.
4. **Not done, the design is silent: characters which are not known in an item which IS there.** `STRING FUNCTION TRIM(B) ... POINTER 0` and `STRING W DELIMITED BY SIZE B DELIMITED BY ','` behind an overflow: run goes on, Java stops with "B is used, but what is in it is not known" (unk1.cbl, unk3.cbl; MF, CBL_ALLOC_MEM). The design says TRIM takes any characters; P9 says the stops for unknown bytes stay. Proposal: in a program which tracks unknown bytes, TRIM and an operand with a delimiter count in `can_fail` too. Today's behaviour, nothing worse.

## Commands for the pool (after midnight, UTC+9)

One run each, in this order; a red one goes back with page, design and code compared.

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'cargo test --locked --no-fail-fast -p cobaltite-java --test looks --test first_without_parameters --test filled_binaries --test programs --test micro_focus --test gnucobol --test files_and_calls --test pointers --test refused_when_run'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'cargo test --locked --no-fail-fast -p cobaltite-cli --test call_cases -- table_and_cases string_turn_cases shared_storage_cases --nocapture'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'COBALTITE_CASES=CHK-063,CHK-064,CHK-065,CHK-066,CHK-067,CHK-079,CHK-080,CHK-141 cargo test --locked --no-fail-fast -p cobaltite-cli --test file_cases -- file_cases rows_of_checks_have_their_programs --nocapture'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'cargo test --locked --no-fail-fast -p cobaltite-cli --test string_subscripts --test strings_cases --test strings_dialects -- --nocapture'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'COBALTITE_THREE_WAYS=string_turn_cases.txt,shared_storage_cases.txt,string_subscripts.rs,undefined-unstring-place-ibm.cbl,strings_cases.txt,looks.rs cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways -- three_ways --exact --nocapture'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'cargo test --locked --no-fail-fast -p cobaltite-cli --test arithmetic_cases -- the_guide_on'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1188-java 'tools/dev/precheck.sh 4bc073078'
```

Counts expected: string_turn_cases 101 programs in three ways, CHK 8, no `kipped`. Any other guide test: `python3 tools/dev/tests-for.py 4bc073078`; the precheck has the docs tests, the changed test files and `results`.

## Binding for the code (design review, round 1, 2026-12-30: pass)

- **ISO 1985 has the same fault** (STRING behind an overflow and UNSTRING without a piece: run goes on, Java stops; ~/.cobaltite/scratch-moved/T1188/review) and is in no row: CALLS-1720 and 1723 run with it too, and the guide names it. RM/COBOL is refused in Java for its signs: nothing to do.
- **CHK-067 stays red-proof:** a subscript whose bytes are not known stops at the beginning (MF, IBM), also where the operand is not come to. The look before the statement stays when the operand itself waits.
- **Five cells of the matrix** (`uns-nodel` partlen in MF, IBM, GC and odo in GC, `uns-delin` odo in GC) say "none: right today", but Java refuses there what run executes. They are refusals with a message which stay: correct the cells.
- The list of functions which cannot fail has a test for each name, and one for a function which is not in it.
- A program whose STRING now takes one step for each sender: compare text, POINTER and the phrases with run for a target which is a part with a variable start, a group and a national item.

## Result

- Code: `can_fail`, `place_can_fail`, `takes_any_characters` in missing.rs; the five users in strings.rs; the target of STRING asks place_can_fail; with `once` the delimiter before its item, in turn the item first.
- Tests: `string_turn_cases.txt` 118 programs, in run, compiled and Java: 0 differ (the three CALLS-1730 remedies and three cases of return 3 included); `looks.rs` (1730; 10 operands which never wait and 10 which do), two new cases in the guide test of string_subscripts.rs; rows CALLS-1727 n o p, CALLS-1730 b. Pool: call_cases string_turn_cases 1/1; three_ways of string_turn_cases 118/118 in three ways, 0 differ; file_cases 8/8 CHK; string_subscripts 16/16, strings_cases 5/5, strings_dialects 17/17.
- Review 2 return (312bc4afc): all five points fixed; see log 23:50. Review 3 return (584511a56): claim and proof labels fixed; see log 00:04. Code passed round 4; wording commit 79987bb04.
- Pool reds outside this task: run1 is red on the base (Cobol.java:307 javac -Werror; with T1221's lock fix temporarily applied and reverted, 7 of 9 binaries passed and looks 16/19, files_and_calls 44/45; the 3 looks and 1 files_and_calls failures and the lib names test are base T1125/other trial reds). run5 red from base T1125 (3 stale `differences.tsv` lines of `looks.rs::the_guide` retired by 3020ed8b0, and `looks.rs::unknown_bytes_change_nothing_else` #6fcee379 MF / #4a5a5f19 GC, the `ADD 1 TO K E(5 / J)` program of its new test, both compiled and Java). run6 red from base T1143 (arithmetic_cases the_guide_on_numbers refuses ADD CORRESPONDING ... ON SIZE ERROR in Java).
- Unit loop on 79987bb04: tests.log green (call_cases table_and_cases/string_turn_cases/shared_storage_cases 3/3, file_cases 8 CHK 2/2, string_subscripts 16/16, strings_cases 5/5, strings_dialects 17/17, three_ways string_turn_cases 118/118 0 differ); docs/rules/text green; precheck 79987bb04 commit/text/check/clippy/rules ok, tests red only base reds.
- Precheck 15f83f3dc against 4bc073078: commit, text, check, clippy, rules ok; tests FAILED only by the base reds above. Logs: selfcheck/T1188-logs/tests.log, precheck-base-reds.log, run1-base-reds.log, cli-tests-base-reds.log, java-lib-base-red.log.
- Open: point 4 of "For the reviewer" (B1 not yet: characters not known in an item which is present) is told in the guide and CALLS-1730 b; its cure is a design change. Outside the task, a wrong result of Java on main: FUNCTION REVERSE of a national item reverses the bytes, not the characters (functions.rs, `TextFunction::Reverse`; nrev.cbl in selfcheck/T1188-logs/found-while-coding.log).
- 2026-12-31 13:05 pm: merged in main b5e9126f3; batch 305 pushed (full test pm-20261231-105428 green; ODBC 37+99; release cost test ok; precheck rc=0 on afc8804a5).
