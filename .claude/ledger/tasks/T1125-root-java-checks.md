---
id: T1125
title: Root 1: one list of checks for each operation in ir, matched without _ by run, compiled and Java
short: 根源：Java 的检查靠手写重复
state: merge-queue
batch: 308
priority: high
size: L
estimate_h: 7
owner: runtime-engineer
worktree: ../koopa-rs-t1125-3
branch: t1125-checks-3
sprint: 306
from_sprint: 303
depends: [T1122, T0941, T0942]
claims: []
updated: 2026-12-31 23:16
progress: 100
kind: code
phases: [study, design, code, unit]
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 1. Joins T1116, T0995 and the rest of T1117.

- Holds T0995 (its file has rows and pages).

- Holds T1117 (its file has rows and pages).

## Slices

Design: `design/checks-of-operations.md` and `design/cases/checks-of-operations.tsv`. Hours are of an agent with its pool runs, from the 10 to 14 h of roots.md and the factor 0.5 of the last rounds. Each slice is merged alone.

| No. | Slice | Closes | h |
| --- | --- | --- | --- |
| 1 | Numbers: `Number` for all operations, ends and conditions; Java settles each (`assigned.rs`: held, never) or refuses; the probe of T1117 in `three_ways/generated.rs`; llvm notes and run's record compared for `Number` | the rest of T1117 | 3 |
| 2 | Undefined and unknown: `checks.rs`; `uses`, `condition_uses`, `end_uses`, `places`, `end_places` are filters; the lines missing in all three (LINAGE, ADVANCING, JSON GENERATE, pointers in conditions); run's record compared with the list (`flow/unlisted.tsv`) | CHK-002 to 005, 011 to 019 | 2.5 |
| 3 | Java takes `before` from the list at the operations of a statement, so also INTO and FROM of file statements; the reads at the end of a statement looked at in all three: the count of a table before a FILE STATUS or RELATIVE KEY, subscripts and lengths of GIVING and RETURNING (roles `after`, `returning` of `flow/unlisted.tsv` go) | T0995, T0563 (WRITE FROM, the name in the message), CHK-001, CHK-026, CHK-027 | 2.5 |
| 4 | Passed, address and reach (end of the storage) where the bytes are read, conditions one by one; the 12 statements of `missing.rs` go; notes and record compared for them | T1118 u1, u2, u3, u5, u5b, u6, u9; T0778; CHK-006 to 009 | 3 |
| 5 | Subscript with its `Within` (T1116), count, part in the list; Java settles them; notes and record compared | what is left of T0563; CHK-010 | 2 |

No slice for the proof at the end: each proves its own check. Before 1, 4 and 5 refuse programs in Java: count over three_ways, tell in docs/using. Order: 2, 1, 3, 4, 5. T0943 is not closed (missing features).

## Cases

`design/cases/checks-of-operations.tsv`: CHK-002 to 005 and 011 to 017 three ways in `apps/cobaltite-cli/tests/checks_cases.txt` (run by `file_cases`), CHK-018 and 019 in `cobaltite-java/tests/sql.rs`. From the review of T0928: DAT-429, MDR-566. docs/using/other-results.md, program SHORTREC: `the_guide_on_other_results`.

## Log
- 2026-12-30 PM: slice 2 also takes: no way asks whether the subscript of the item after RETURNING is known (`checks::of_end` leaves it out), found by T1009.
- 2026-12-30 PM: slice 2 also takes point 2 of t1118/design-review-5.md: a missing parameter BY CONTENT / BY VALUE of a routine gives an empty copy without a word (CBL_AND, CBL_TOUPPER; 296, run), 57.5 points.
- 2026-12-30 PM: slice 2 also takes CALLS-1236 (subscript behind a size error on memory of CBL_ALLOC_MEM), beside 1220 to 1231.

- 2026-12-29 pm: takes over T0563 (brief: tasks/done/T0563-java-unknown-places-other-statements.md); its points are part of this task.

- 2026-12-29: design corrected after review 1. Slice 2 written, nothing compiled or run. Found: Java went on without a word after GO TO ... DEPENDING ON with a COMP-5 number which is not known, and named private-use characters for a CALL by a name which is not known; both corrected.

- 2026-12-29 15:30: review 2 answered in ~/.cobaltite/patches/batch296/t1125-review-2.patch (on fc9b49957; nothing compiled or run, only javac and precheck text). (1) LINAGE at OPEN OUTPUT/EXTEND and where a WRITE turns the page, three ways: `turns_page`, `of_page`; CHK-011 goes on, CHK-021 and 022 stop, CTL-274. OPEN INPUT and I-O of a file with LINAGE are refused before the run in every dialect already, so no program shows that part. A WRITE to a file which is not open now has status 48 instead of the message about the number. (2) The recorder notes the role of a read (`after`, `returning`, `storage`), unlisted.tsv excuses by it and never an item without one. Still to prove in the pool: take `l.linage(f)` of Open out once, flow_trace must be red. The tsv lines are by reading and may need correction at the first run. (3) SUPPRESS without WHEN is not checked: CHK-012, 024 go on, 023 (WHEN) stops. Found besides: CALL USING E(N) or E(1)(1:N) with N not known said "a subscript is 0"; now "N is used, but what is in it is not known" (CHK-025).

- 2026-12-29 15:36: slice 1, first part: ~/.cobaltite/patches/batch296/t1125-slice1-numbers-probe.patch (independent of the review patch; not compiled). The probe of T1117 in three_ways/generated.rs: all statements and 45 more, with a zoned or packed number that is unset, or has letters, spaces, LOW-VALUES. The 45 forms were tried with run of the old binary in MF, IBM and GC: all accepted, 65 of 135 stop with letters. Not written: `Number` in checks.rs, the notes of llvm, the settling in Java. Order for these: run the probe (`COBALTITE_THREE_WAYS='generated::*'`), correct what it finds; for run, a number which is read is already compared as a read (`Defined`), so `Number` adds something only for Java and llvm, and what Java would refuse has to be counted first.

- 2026-12-29 15:59: main 71a5ff7b3 (batch 295) merged into fc9b49957 plus the review patch, not committed (MERGE_HEAD is set in the worktree, all in the index); nothing compiled. Patches against main in ~/.cobaltite/patches/batch296/: t1125-on-main-71a5ff7b3.patch, then t1125-slice1-numbers-probe.patch (its row is TWC-044 now). At the first run: sql.rs numbers_and_names…#b03cd3f0 in differences.tsv has another hash, as its programs changed; results.tsv is that of main, so changed results of run need `Changed-results:` in the commit.

- 2026-12-29 18:43: three_ways of batch 296 (tree refs/join296/30): 45 programs of known kinds have lines, 16 lines that nothing needs are out; 114 programs with defects and 13 with another first message stay without a line, list ~/.cobaltite/logs/b296-three-ways-defects.txt, outputs b296-three-ways-defects-diff.txt. The recorder marks of flow_trace and `Defined` for the program name of LINK and XCTL are in the same patch: ~/.cobaltite/patches/batch296/b296-three-ways-lines.patch.

- 2026-12-29 19:12: Java and invalid digits (base refs/join296/36): ~/.cobaltite/patches/batch296/b296-java-invalid-digits.patch. The probe in three_ways/generated.rs showed older defects of Java: `ALL '1A5B'` was judged by its first character, a caller decoded what a program called put into its group, POINTER was stored though the statement did nothing, a number with a leading or separate sign was read as a number where its characters count. 75 programs agree now. Handed over: packed items with an even number of digits whose first half byte is not zero (`field_type` and `find_filled` have to give them one digit more, `Cobol.fromPacked` refuses it now).

- 2026-12-30 13:27 task-investigator: studies/T1125.md and selfcheck/T1125-points.md (slice 1). The branch is in main (batch 296), nothing to take. Root smaller: holes H1 (run, compiled), H2 (Java, RETURNING), then a probe; decisions D1 to D3.

- 2026-12-30 13:40 feasibility-checker: study PASS, slices 1 to 4, points 1 to 7 of studies/T1125.md "Feasibility" binding (look at the turn of a receiver; 1 and 2 after T1127; 3 free now); points P11 to P15 added.

- 2026-12-30 16:07 runtime-engineer: code of slices 1, 2, 4 written, NOT committed: in the worktree ../koopa-rs-t1125-design on 55d83e377 (batch302 with batch 301 merged); copy ~/.cobaltite/scratch-moved/T1125/work-now.patch. State of the runs: the pool ran an earlier state of it once (selfcheck/T1125-logs/code-run1.log): 119 of 120 programs of CHK-029 to 132 in the three ways, opentp1, flow_trace 48 of 48 green; CHK-073 is Java with other words (now `wrong`). Not run at all: looks.rs with its new rows and the guide, the probe (TWC-046 to 049), the unit test the_first_receiver_with_a_turn (red once, corrected), CHK-095, 138 to 140, controls, results_of_run. The machine went away in the second run.
- Deviation from the design, to be decided (section 5, "`run`" last line and "Compiled programs" 4): it lets `forget_changed`, `forget_places` and `forget` drop ALL marks of the program if a receiver is not there. With rule A an UNSTRING with one piece INTO A EX(K), K = 0, or a CALL ... ON EXCEPTION goes on then, and every other undefined byte of the program is used later without a word; today the run stops at the statement. Not done so: UNSTRING and a CALL keep today's stop there (CHK-079 stays defect), and SET of pointers asks before the statement and at the turn (CHK-139, 140). Proposal: leave out only the place which is not there, as nothing can be put into it, and keep the other marks. Evidence by reading; tomorrow/controls.sh shows it (MUT=forget, MUT=skip with t1125-gf.cbl).
- Second deviation: run and compiled in one commit instead of two, to save a run of the pool. CHK-138: CALL ... RETURNING E(K) which is not there goes on in run as today.
- (renewed, no t1125-gf.cbl any more) Tomorrow, on the first machine: `~/.cobaltite/scratch-moved/T1125/tomorrow/go.sh tests` (clean tree, log ../tests.log), then `go.sh controls` (patches only the copy in the pool, log ../controls.log). After green: lines of differences.tsv for the probe, `Changed-results:`, commit, precheck, gate. selfcheck/T1125-code.tsv is a draft: its controls say NOT RUN YET.
- 2026-12-30 16:44 runtime-engineer: cargo check --tests of cobaltite-ir, interp, llvm, java and cli on this machine: no error, no warning (~/.cobaltite/scratch-moved/T1125/local-check.log). Nothing committed.

- 2026-12-30 16:48 runtime-engineer: PM decided the open point: a place which is not there is passed over alone where marks are forgotten, all other marks stay. Done in run (`forget_places`), compiled (`forget`) and Java (`definesIfFound`, which forgot all of the program as well); a pointer is defined where it is stored (`put_address`, `cbl_put_address`, `point_to`). Changed sentences for the design reviewer: section 5, "Where marks are forgotten, ..." (end of "`run`"), "Compiled programs" 4, "Java" 4, "The list by moments" (SET of pointers), one bold line in "Old and new", first line of Known limits. New rows CHK-141 to 143. CHK-079 holds in run and compiled; its state stays `defect` for Java alone, which stops as in CALLS-1222 (T1188).
- 2026-12-30 16:48 runtime-engineer: newly stops too (old build: goes on, run and Java): behind a shorter record of IBM, a CALL whose item of RETURNING is not there, or SET with a pointer that is not there before, and LATER a use of undefined bytes (CHK-142, 143). Before, all marks were forgotten there. In the guide in bold.
- 2026-12-30 16:48 runtime-engineer: a `git checkout-index -f -a` of mine reset the uncommitted tree once; restored from work-now.patch, taken seconds before, and compared: same bytes.
- 2026-12-30 16:59 runtime-engineer: after the change cargo check --tests of interp, llvm, java without a warning, javac of the runtime, docs tests 11/11 (local-check2.log). For the code reviewer: ~/.cobaltite/scratch-moved/T1125/work-now.patch on 55d83e377. Not committed.

- 2026-12-30 17:12 runtime-engineer: both reviews answered (T1125-review-5.md, T1125-review-code-1.md). One rule: a mark goes only where and when a value is stored. `forgotten` is now `stored_into`; run and compiled take nothing before an operation of which it tells the receivers. The exception for SET in `used_at` is gone, CHK-140 is `ok`. Table of all operations: design/checks-of-operations.md, section 5, "Where marks are taken away".
- 2026-12-30 17:12 runtime-engineer, CALL ... RETURNING: not written here, waits for T0048 (`call_forgotten_before`). CHK-146 and 147 are `defect` in all three until both are in the batch; then `wrong` in checks_cases.txt has to become `yes` (the test fails until that is done). No task id stands in the design or the table, by the rule of the docs. Two gaps of T0048 seen by reading: Java keeps `call_forgotten`, and `call_forgotten_before` holds only for a program with a file which `tracks` (IBM), so not for Micro Focus after ACCEPT ... FROM ENVIRONMENT, nor for INVOKE.
- 2026-12-30 17:12 runtime-engineer, for the PM: still silent, not changed: before SORT, MERGE, RETURN, screen and message statements, reports, FREE, SET pointer UP BY and CANCEL all marks of the program go (`stored_into` gives `None`). Named in the design as not yet.
- 2026-12-30 17:12 runtime-engineer: code review 2 to 9 done: way out for SET ADDRESS OF (three statements, example MOVED), later use named, calls.md names CHK-059 and CHK-073, MQI test (CHK-149, needs tools/mq-test.sh) and undefined argument of OpenTP1 (CHK-148), the_guide with each row, CHK-095 and CALLS-1236, first_at_turn once, comment of Turns.

- 2026-12-30 17:21 runtime-engineer: second readings answered (T1125-review-6.md, T1125-review-code-2.md). Java defines a pointer before it stores it (CHK-150). The same fault in compiled programs at INITIALIZE G(M(2)): `a subscript of G is 0`, also in the old build (CHK-151, corrected: `fills`). SET UP BY is in `stored_into` (CHK-155: a later use of undefined bytes stops, new). Rows for what stays silent, for T1228: XML PARSE (CHK-152), PERFORM of a section with parameters (153), CANCEL (154). Java and INDD at the end of its file: named in the design and the code. CHK-148 is `defect` as CHK-137. Guide names what goes on in silence.
- 2026-12-30 17:21 runtime-engineer: before the commit: go.sh tests, controls and mq, then the counts in selfcheck/T1125-code.tsv.

- 2026-12-30 18:08 runtime-engineer: joined in ../koopa-rs-b303try, branch batch303-try: 224c98337 (merge), e9565d3eb (join). List of checks.rs has moments and uses; before a CALL run and compiled ask end_uses_before_call and pass over a place which is not there; RETURNING keeps its marks (CHK-146, 147 right in run and compiled, Java not); CHK-098 changes: nothing is called, so nothing reaches the record, ON EXCEPTION is done (Java stops). INITIALIZE as T1142 has it: marks go where a piece is put, but those of READ and ACCEPT in the whole item, FILLER too: not by the rule, named in the design as not yet. cargo check --tests of ir, interp, llvm, java, cli, runtime without a warning; docs tests 11/11. go.sh takes this tree by default. The rows and cases of side-t1125 are older than those of the join.

## Time
- 2026-12-31 21:00 → 2026-12-31 21:15 runtime-engineer (15 min; unit return, move to 307)
- 2026-12-31 19:06 → 2026-12-31 19:50 runtime-engineer (44 min; code return 3)
- 2026-12-31 17:55 → 2026-12-31 19:00 runtime-engineer (65 min; code return 2)
- 2026-12-31 17:20 → 2026-12-31 17:43 runtime-engineer (23 min; code return 1)
- 2026-12-31 14:29 → 2026-12-31 14:51 runtime-engineer (22 min; re-cut on next, session ended)
- 2026-12-31 14:55 → 2026-12-31 15:50 runtime-engineer (session ended during a pool wait)
- 2026-12-31 15:58 → 2026-12-31 17:16 runtime-engineer (78 min; base comparison, difference lines, controls, precheck)

- 2026-12-30 18:00 → 2026-12-30 18:08 runtime-engineer (join in batch303-try)

- 2026-12-30 17:18 → 2026-12-30 17:21 runtime-engineer (second readings)

- 2026-12-30 17:06 → 2026-12-30 17:12 runtime-engineer (answers to the design review and the code review)

- 2026-12-30 16:45 → 2026-12-30 16:48 runtime-engineer (marks of a place which is not there)

- 2026-12-30 14:53 → 2026-12-30 16:07 runtime-engineer (code of slices 1, 2, 4; about 40 minutes of it at the usage limit)

- 2026-12-30 13:28 (first trial; reading before it not counted) → 2026-12-30 13:40 feasibility-checker (study check, no pool)

- 2026-12-30 12:48 → 2026-12-30 13:27 task-investigator (study; read-only, trials with the binary of 12:41)

- 2026-12-29 18:44 → 2026-12-29 19:13 runtime-engineer (invalid digits in Java)

- 2026-12-29 18:18 → 2026-12-29 18:44 runtime-engineer (three_ways and flow_trace of batch 296)

- 2026-12-29 15:57 → 2026-12-29 15:59 runtime-engineer (main with batch 295 taken in, no machine)

- 2026-12-29 15:13 → 2026-12-29 15:36 runtime-engineer (corrections of review 2; slice 1: only the probe)

- 2026-12-29 14:22 → 2026-12-29 15:13 runtime-engineer (slice 2: compile, test)

- 2026-12-29 14:03 → 2026-12-29 14:20 runtime-engineer (slice 2, then 1)
- 2026-12-29 13:13 → 2026-12-29 13:46 runtime-engineer (design only; most of it went into the correction of T0928)

## Result

Now (after code return 2): one commit on main (delivery 307), branch t1125-checks-3; before: 2c7f9f1ce on batch306 5d88baf43, branch t1125-checks-2, worktree ../koopa-rs-t1125-2. precheck against 5d88baf43 ok on all steps; call_cases 13, flow_trace 48, interp sql 515 passed (selfcheck/T1125-logs). The reds of the earlier base are gone.

- Affected, beside the list below: Micro Focus programs with SET pointer UP BY or DOWN BY keep their marks over it (a later use stops; CHK-155) and carry them with MOVE (a MOVE which stopped goes on with HOSTFD; CHK-156). Told in docs/using/other-results.md (en, zh, ja).
- CHK-157 and 158: defects of Java, T1312.
- Return 2: the item of RETURNING of CALL and INVOKE keeps its marks until it gets a value in every program which can have undefined bytes (HOSTFD, ACCEPT ... FROM ENVIRONMENT, IBM), in all ways which execute it (CHK-146, 147, 160 to 162). Affected: such programs now stop at a later use where ON EXCEPTION was done; 146 and 147 newly in Java. A function gives its value into an item of its own, so nothing is visible there.

Code of slices 1, 2 and 4 of the passed design (a90f9427a), branch t1125-checks, head 9b209fd32, base 73bd81a71 (next, given up; the change goes to main as one commit later: `git merge-tree --write-tree --merge-base 73bd81a71 main t1125-checks`).

- Affected: in run and compiled programs, while some bytes are undefined or not known, a place to which a statement does not come no longer stops the run; `ADD 1 TO K TN(K)` and `SET ADDRESS OF` with a moved operand now stop where the new bytes are unknown; docs/using/other-results.md, "Receivers and subscripts while bytes are not known" (en, zh, ja). One program of the tests changes its result with run (looks.rs::looks_at_new_memory, told in Changed-results).
- precheck (selfcheck/T1125-logs/precheck-base-reds.log): commit, text, check, clippy, results ok; tests 1 failed, three_ways selection::programs_of_the_case_tables (XEF cases of next have no rows). Red on next too: rules (unspecified.rs::old_names_of_retired_points_are_told, 9 against 8). call_cases (6 of 63, 4 of 1026, a panic in cobaltite-native), flow_trace (2 differences) and interp sql (1) are red on next in the same way.
- Not from this change, found by the probe and recorded with their causes (differences.tsv, rows CHK-057, CHK-126): Java or compiled programs differ from run in DIVIDE BY 0 with a missing item, FUNCTION LENGTH of a bad part, ACCEPT into a missing item, a division by zero in a subscript under ON SIZE ERROR, the names in a message.
- Small, not done: apps/cobaltite-cli/tests/three_ways.rs:829 should read a repository file with CR LF replaced (precheck "look again").
- Still open by the design: SORT, MERGE, RETURN, FREE, CANCEL, XML PARSE, reports, screen, messages and PERFORM of a section with parameters take all bytes of the program as given (CHK-152 to 154).

Earlier work (before the re-cut):

Slice 2: be4b9f58d, 97c0946f4, fc9b49957 (one line of three_ways/differences.tsv) on t1125-checks (base 567e48f39). precheck of 97c0946f4: ok. Beyond it, green on the same code apart from the last clippy correction: DAT-355, DAT-429, MDR-450, MDR-566; interp mf_hostfd, sql, markup, recording, cics, cics_options, dli, objects, mf_record_locks, pointers, communication; java mf_hostfd, files_and_calls, messages_in_source_encoding, descriptions, objects, mf_record_locks, pointers.

Found while testing:

- SUPPRESS: what it leaves out is used too, as the text before any suppression has to fit (LR 6.4 pp. 376, 484). The list said otherwise; CHK-012 corrected.
- INVOKE: object and method name were in no list for undefined bytes; found by the comparison of run's record with the list. CHK-020 (run; compiled and Java refuse objects of IBM).
- Count for (f), three_ways over all programs at 97c0946f4 (42008 programs, 384 s): 157 stop in run with "READ left it undefined"; 155 of them stop at the same place with the binary of main of Dec 29 00:53, the other 2 are the MF tests of UFI041 at a DISPLAY, which came into the base later (f97f0d338). So no program of the corpus ran before and stops now. Not in this count: EXEC SQL, CICS, DL/I, NIST, and the case tables.
- That run was red with 48 findings: 1 of this task (corrected), 39 seen at 567e48f39 too, 8 not compared with the base (2 of UCA053 and UCA057, 6 lines of messages.tsv which nothing needs). 31 of the lines of differences.tsv are still in batch295.
- Open, for `unlisted.tsv`: the count N of a table before a FILE STATUS or RELATIVE KEY, and subscripts and lengths of GIVING and RETURNING, are read after the statement without a look at undefined bytes, in each way.
- The markup test of Java did not compile its runtime at 567e48f39 (CobolByteFiles missing); taken over from batch295, the same file.

Design in branch t1125-design (567e48f39, on t0928-on-java with batch295): `design/checks-of-operations.md`, ten cases. No code. design_cases, docs_contents, manual_pages pass.

## Notes for others

## Review 1 (RETURN)

By reading, plus trials with the old `target/debug` binary (Dec 29 00:53). I compiled and ran nothing of 61de52956 itself. No line holds up part 1.

**1. 6be3fab3b and 61de52956: PASS.**
- **calls-080, 178 to 181: they really stop, not only the row.** `java/src/calls.rs:1308` writes a `throw` with the words of `cobaltite_ir::passed` (47fb7e196, already in the base). The `yes` way compares status not 0, output and `--- told` (`call_cases.rs`, `fits`). The old binary still refused them as "not supported in Java", so the former `no` was stale.
- **MDR-217, MDR-465: true reason.** A literal subscript outside its table gets there only as 0 with RDW (`types.rs:1280`, `check_record_word`).
- **DAT-355: refused, and the crash is reproduced on the old binary** (DISPLAY, MOVE, INSPECT, STRING, ACCEPT, CALL, ADD). All reach the new refusal in `places.rs:76`.
- Note, one word false, `places.rs:77`: `01 A PIC X(2). 66 R RENAMES A.` crashed at the same place and is now told "an item of level 77". HRLHLHPDF40L allows level 01 too. Write "level 01 or 77" and add a case. C2 M1 R1 G0 U1. Next commit is enough.
- Note, no case: `T(Z)` with Z = 0 and RDW. `mf-directives.md:75` says Java stops; mdr-450 stops earlier, at `C(1, I)` with I = 3. Its words "has to be from 1 to 2" are not true with RDW (HRCDRHCDIR95). C3 M2 R1 G1 U2.

**2. T1125, 567e48f39: RETURN, small.** One list is the right cure for a forgotten check, but these are missing:
- `checks-of-operations.md:41-51`: no `Check` for the end of the storage (`beyond_parameter`, `beyond_address`; calls-061), nor for the composite subscript (`Within`: BOUND, NOBOUND, RDW). `Subscript(place, n)` "is in its table" is wrong for Micro Focus there (HRCDRHCDIR1H), and T1116 is to join. C6 M6 R5 G5 U5.
- Section 5 step 1 against CHK-007 to 009: `before` checks `Defined` for all places, so an undefined subscript of an UNSTRING target which is not reached stops the run, while a missing argument there does not. Say which is meant, with the page, and add a row. C4 M3 R2 G3 U4.
- `?` cells: section 9 does not name them and no CHK row has them. Unknown for `READ INTO`, `Switch`, `Call`/`Invoke`, `Leave`/`Stop` decides whether Java gives a wrong result without a word. Look at these before slice 2. `Allocate` and `Markup` can wait. C6 M4 R4 G3 U5.
- Section 4 has no line for CICS, DL/I, `XmlEvent`, SORT USING/GIVING, `Perform`, `Close`, though the match without `_` needs them all. C3 M4 R3 G4 U4.
- **Slices** (only in the task file): 1 to 4 are useful alone, 5 closes little. 6, the proof, comes last, so 1 to 5 rest on an unproved list: compare run's recorder and llvm's notes with the list in each slice, for its check. C3 M6 R3 G5 U5.
- Section 6: a program whose list does not match, or with a check left over in Java, is refused. Count over three_ways which programs run today and would stop, and name them in docs/using. For compiled programs a mismatch is our defect: say "internal error", not "not supported". C5 M3 R4 G3 U4.

## Review 2 (RETURN)

T1125 slice 2 (567e48f39..fc9b49957): **RETURN, for points 1 and 2.** By reading; nothing compiled or run by me, no files written.
1. checks.rs `linage` (Open and Write), CHK-011: two new stops the page does not support. LR 6.4 p. 190 uses the items at OPEN OUTPUT, then only at ADVANCING PAGE or page overflow. CHK-011's one WRITE stays on its page, yet stops with "N is used". Also `Operation::Open { mode: _ }` checks them for OPEN INPUT, where the clause is not effective ("effective for … OUTPUT or EXTEND"). `open input g` with `linage is n lines` and an undefined N went on before and now stops, by the code; no row and no guide line has it. The cause is `page()` (interp files.rs:462, called at 382 and 659), which reads too early. Look by mode, and at a WRITE only when the page turns; then correct CHK-011, section 9 and the guide. C6 M2 R2 G2 U5
2. flow/unlisted.tsv excuses too much, so the proof has holes. `both Open N` covers any item named N, also `LINAGE IS N` of CHK-004: drop `l.linage(f)` for Open and that N is still excused. `defined Call I|J|L|N|X` does the same for arguments of these names, and `known Call *` for the called name (CHK-019). Cics, Dli and Markup `*` also hide what checks.rs does list for them (`command_uses`, `counts`, namespace). The reasons are true of the reads meant, not of all these lines cover. Mark late reads in the recorder, or excuse by role and program instead of by name. C4 M5 R3 G4 U4
3. CHK-012 and guide, `SUPPRESS N`: pp. 376 and 484 only say the receiver must be large enough for the text before suppression, not that the item's content is used. `json generate j from r2 suppress n` is a natural way to leave out the missing item, and now stops. Call it our reading in row and guide, or do not check an item suppressed without WHEN. C4 M2 R2 G1 U3
Right: ADVANCING, RELATIVE KEY (not for sequential WRITE, REWRITE, DELETE), pointers, INVOKE object and method, names and numbers of CICS and DL/I; I found nothing only written that counts as `Defined`, beyond the UNSTRING targets, which were checked before too. CHK-013 follows p. 471. The six design points are answered.
Java: takes the same lists, now also for GO TO DEPENDING ON and CALL. Still open and told: READ INTO E(N) (CHK-001), INVOKE (CHK-020).
Guide: en, zh and ja agree. Note: "stops at each statement which uses" is too wide, as section 9 excepts the count before a FILE STATUS and the subscripts of GIVING and RETURNING. C2 M1 R1 G1 U2

- 2026-12-29 19:46 pm: slice 4 goes to T1118 (worktree koopa-rs-t1133-java-usings); not to be done here.

- 2026-12-29 20:06–20:25 runtime-engineer: batch 296, `three_ways` parts the long free-format lines of Micro Focus programs where it writes them (ids and keys stay). Patch on join 48: `~/.cobaltite/patches/batch296/three-ways-parted-on-48.patch`. 463 programs have such a line, 330 can run here, 181 of them are in results.tsv, 56 of these changed. With `cobaltite.295` the parted and the unparted text give the same for each program that runs. Two new Java differences have a line in differences.tsv (position of PERFORM VARYING; words of an OS error for a lock file).
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | crates/cobaltite-llvm/src/emit.rs, `evaluate` / `expression` | compiled: all items of an expression are read before anything is computed, so `1 / K + Q` and `0 ** K + Q` (K = 0, Q a missing parameter) end for Q where run has the size error, goes on or tells the division by zero; IBM, MF, GC. Row CALLS-889, lines in differences.tsv | HRLHLHPDF620S001 | T1118 | 1 | a rare form
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | crates/cobaltite-llvm/src/emit.rs, CALL | compiled, GnuCOBOL: `CALL 'SUBX' USING T(1:1)` with T missing goes into the called program, run and Java end at the CALL. Row CALLS-890 | HRLHLHPDF620S001 | T1118 | 1 | a rare form
- 2026-12-30 13:32 pm: cut again (studies/T1125.md): slices 1 to 4 (H1 in run, H1 compiled, H2, the probe). D1: no Step list. D2: H1 first, H2 next. D3: a line in found.md, web search with T1208. H3, H4: T1188 and after T1127. The old worktree and branch go.
- 2026-12-30 13:55 pm: study passed; slice 3 is T1215. Slices 1, 2, 4: design now on the branch of T1127, code after T1127 is merged.
- 2026-12-30 14:09 internal-designer: design of slices 1, 2 and 4 submitted: a7cbb83c6 in branch t1125-design-2, worktree ../koopa-rs-t1125-design, on t1127-shared-storage-code 28fa02412 (the name t1125-design is taken by the first design). design/checks-of-operations.md sections 5 ("When an operand is asked") and 7 (probe); CHK-029 to 098 (68 rows), TWC-046 to 049. Self-check selfcheck/T1125-design.tsv, logs selfcheck/T1125-logs/design-*.log. Docs tests green. No code, no pool.
- 2026-12-30 14:36 internal-designer: design submitted again: 977fceced (review 1, six points). Missing dimension: how an operation finds its operands (each receiver, once, in turn) and what moves one (subscript, part, count, address, own value). selfcheck/T1125-matrix.tsv (203 cells), rows CHK-099 to 128, TWC-050, log selfcheck/T1125-logs/design-round2.log. Docs tests 11/11.
- 2026-12-30 14:45 internal-designer: design submitted a third time: 4669ba7e7 (review 2). GnuCOBOL in-turn statements out (T1246; their text is in 977fceced), passes_over false for what moves an operand in another way, defects CHK-127, 132 to 135 told. Matrix 108 cells with the moving operand. Docs tests 11/11.
- 2026-12-30 14:51 internal-designer: design submitted a fourth time: a90f9427a (P20: the CALLs of the MQI and OpenTP1 ask only while some byte is undefined or not known; CHK-136, 137, log design-round4.log). Docs tests 11/11.
- PM 2026-12-30 16:42: a receiver which is not there passes over its own place only, the other marks stay (design section 5).
- 2026-12-31 13:05 pm: wake.py: design passed round 4; code review 2 patch on fc9b49957 not applied since 12-29; resume when pool free.
- 2026-12-31 14:40 pm: code loop resumed (agent dispatched 14:28, base origin/next 7644d00be, design a90f9427a); state doing.
- 2026-12-31 14:32 runtime-engineer: re-cut t1125-checks on origin/next 7644d00be; applied the T1125 trial (3020ed8b0) and join e9565d3eb by cherry-pick, resolved 18 conflicts (checks.rs from e9565 + T1134 End::Chain; llvm fills kept as next's T1142; Java/opentp1/looks both sides; docs both sides; calls.tsv 9 rows from trial with next's new rows). commit 92268d378. cargo check --workspace --tests clean. Running tests in pool.
- 2026-12-31 17:10 runtime-engineer: tests of the new code on next: merge fixed (CHK-151 compiled INITIALIZE), rows and guide follow T1188, known differences of the probe, controls all red (selfcheck/T1125-logs/controls*.log); commit e25730903; precheck repeated on another machine as the first one's machine ended.
- 2026-12-31 17:43 runtime-engineer: code return 1 answered (points 1 to 5 and the small ones) on batch306; commit 556f24cf3; precheck ok.
- 2026-12-31 17:49 runtime-engineer: CHK-149 run with the MQ client on 556f24cf3: ok (selfcheck/T1125-logs/mq.log).
- 2026-12-31 19:00 runtime-engineer: code return 2 answered; commit 7b384b8d4 on 5d88baf43; every old/new sentence run on base and commit (selfcheck/T1125-logs/claims/); INVOKE fixed too (CHK-162).
- 2026-12-31 19:50 runtime-engineer: code return 3 answered (compiled INVOKE marks what the runtime gave; Java at the end of invoke; guide list; comment); commit 2c7f9f1ce on 5d88baf43.
- 2026-12-31 21:15 runtime-engineer: unit return answered (stale texts: guide, UKC-128, design line, the_guide_on_a_call... returning case, told lines); put on main 307 as one commit; of_stored named in checks.rs and when.rs; targeted tests green (selfcheck/T1125-logs/tests.log).
- 2026-12-31 22:27 runtime-engineer: unit return answered (stale differences line, CHK-057 words); commit 29859199e; selection and design_cases green.
- 2027-01-01 02:46 pm: integration test of 308: run 6.1 % slower than 307 (bound 5 %), measured with 9 rounds; cause sought on b308-speed; the comparison was planned in it/B308.md and forgotten by the PM until 02:31
