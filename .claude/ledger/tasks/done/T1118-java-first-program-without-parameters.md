---
id: T1118
title: Java goes on with empty parameters where run ends: the first program has USING and is run without them
short: Java：首个程序缺少参数时应停止
state: merged
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree: ../koopa-rs-t1118-on-t1126
branch: t1118-looks
depends: [T1126]
claims: []
progress: 100
batch: 297
updated: 2026-12-30 05:28
---

## Brief

Wrong result: Java exit 0, run ends with 'P is used, but the program was called without it' (exit 3). 137 lines of three_ways/differences.tsv have this cause. First version f206bc639 (taken back from batch 294), returned by the review: see the note to a41397, points in the review of 2026-12-29 12:12 (ADDRESS OF, UNSTRING, STRING overflow, SIZE ERROR are not reached; FILE STATUS, RELATIVE KEY, ASSIGN are missed; READ INTO AT END in the guide).

## Log
- 2026-12-30 PM: K4 (looks before a CALL of a library routine) leaves this task: the order of a routine is T1009's design. This task keeps K3. Cause of the return: one order was described in two designs.
- 2026-12-29 PM: the run and compiled side of CALLS-1220 to 1231 goes to T1125, slice 2.

- 2026-12-29 pm: takes over T0778 (brief: tasks/done/T0778-java-reach-and-or.md); its points are part of this task.

- 2026-12-29 12:22 Read only (grammar-engineer), no code begun. Not from 7f2f38920: a smaller way. The parameters of the first program are always a `Cobol.Area`, so the check can stand where the bytes are read or written: `Area.storage()` looks at `calledWithout`, after "has no address"; `CobolSql.parameters` calls `calledWithout` for all without a description; `reach` keeps only the check of the length. That has UNSTRING, READ INTO, FILE STATUS, keys, ASSIGN, conditions and the programs in it. ADDRESS OF reads no bytes and gives the null address.
  - Places where Java reads too early: `Cobol.known(...)` before a statement (only if the parameter is there); STRING puts all texts together first (`string_by_items`, each only without an overflow; `take_clearing` too); `pieces.next(t())` of UNSTRING (the way with `hasNext`); UNSTRING DELIMITED BY T with a wrong POINTER.
  - Places where Java does not read and run stops: Q in `Q / K ON SIZE ERROR` with K = 0; a target in which the result does not fit, as run finds the target first; T passed by CALL (`shareWith`); INTO T of a STRING with a wrong POINTER.
  - 31 programs, most of them tried with run: ~/.cobaltite/patches/batch295/t1118/ (u*, a*, b*, c*.cbl).
- 2026-12-29 Compared by reading with batch295/java-295 (tree koopa-rs-java-values-294, 6a0678cee; not run). It covers the silent wrong result; close it with java-295:
  - Stops where run stops, same text: MOVE, DISPLAY, ADD, COMPUTE without a division, INITIALIZE, INSPECT, ACCEPT, SET, GO TO, conditions one by one (AND, OR, EVALUATE).
  - Refused before the first statement (`cannot_start_without`), so never silent: STRING, UNSTRING, a division, a computation with ON SIZE ERROR, READ INTO, FILE STATUS, RELATIVE KEY, ASSIGN, LINAGE, SQL, a part passed by CALL, contained programs. With `[[parameters]]` they run.
  - Lost by that against main: u1, u2, u3, u5, u5b came to their end in Java as in run and are now refused. The guide says so. The check where the bytes are read (tree koopa-rs-t1118, not compiled) would run them; it belongs to step B of root 1.
  - Left, not covered: `SET P TO ADDRESS OF T` for a missing T (u6). ir/unknown.rs `places` gives `Address::Of`, so Java writes `Cobol.known(t())` before the SET and ends with "a record is used, but it has no address"; run gives NULL. Seen with the built program of main; the lines are the same in java-295. `IF ADDRESS OF T = NULL` has no such line (u9). Rows needed: SET and IF with ADDRESS OF a missing parameter; the patch is Java leaving out `Address::Of` in `unknown_before`.
  - Left, text only: a use of T in a program with ADDRESS OF T says "a record is used" in Java, "T is used" in run.

- 2026-12-29 14:02 The ADDRESS OF part, on batch295 82e4e6451: branch t1118-address-295, worktree /home/demo/Workspaces/koopa-rs-t1118-295. SET and IF with ADDRESS OF a missing parameter give null in Java (CALLS-746, 747). Found with it: a parameter which the description gives ended Java before the first statement if the program takes its address; corrected (CALLS-748). SET P TO ADDRESS OF an item whose bytes are not known ended run, but the address needs none of them; corrected in `unknown::checked` (CALLS-749). u1 to u5b stay refused until step B of T1125.
- The batch had three stale expectations, red without this work: two tests of refused_when_run.rs (words of T0994) and the line address-passed.cbl of differences.tsv. Corrected in the same commit, with the message in docs/using/calls.md.
- 2026-12-29 14:10 Committed as 82f3a2169; precheck against 82e4e6451: see its result in the report. Whole three_ways and NIST not run.

- 2026-12-29 19:44 java-engineer: case table written, no code (progress 15: step 1 of code, tests, docs). CALLS-844 to 874 in the worktree, not committed. Found: the silent wrong result of the brief is gone in this tree (batch 295, `cannot_start_without`); 14 lines of differences.tsv are left with this cause and 1 with the class library, all "refused before the first statement". What is left of the task is lifting that refusal. Run tried by hand with the binary of Dec 29 00:53 on the 31 programs and about 65 more (~/.cobaltite/patches/batch297/t1133/missing/gen.py, gen2.py); Java only read.
- 2026-12-29 19:45 java-engineer: PM decided: written here, T1125 slice 4 no longer has it; the tree koopa-rs-t1118 may be used. Code begun, no pool yet.

- 2026-12-29 20:11 java-engineer: code, tests, tables, design and docs (en, zh, ja) written with points 10 to 15; nothing compiled (Rust) or run in the pool, not committed. The runtime .java files compile with javac. About 120 test programs were run with the old binary of `run` first: as the rows say; one kind follows this tree, not that binary (STRING with a function, `string-subscripts` = once). Patch: ~/.cobaltite/patches/batch297/t1133/t1118.patch.
- 2026-12-29 21:10 java-engineer: committed alone, 32a0876a4 on cf24bf574 (branch t1133-java-usings). The last pool run (r3) ended green, 8 of 8 binaries; no pool run after it. Not run: the commands of ~/.cobaltite/patches/batch297/t1118/tomorrow.sh <machine>, and the full precheck.sh (only its text part, no finding).
- 2026-12-29 21:38 java-engineer: points 1 and 2 of review 2 corrected; on main of batch 296 (5d6c02abe). NOT compiled and no Rust test run on this base (no machine); only the runtime .java files went through javac and rustfmt read the .rs files. Blocked: waits for a machine.
  - Base: commit c9d05fc3f, branch t1133-java-usings (32a0876a4 rebased; that one is kept as branch t1118-before-main, to be deleted once this is merged). The worktree is clean.
  - Correction: `cd /home/demo/Workspaces/koopa-rs-t1133-java-usings && git apply --index ~/.cobaltite/patches/batch297/t1118/correction.patch` (20 files), then `~/.cobaltite/patches/batch297/t1118/tomorrow.sh <machine>`; commit, `tools/dev/precheck.sh 5d6c02abe`, review.
  - T1133 comes on top, in the same worktree.
- 2026-12-29 22:02 java-engineer: point 1 of review 3: one rule for every look which the translator writes before a statement. NOT compiled, no Rust test run (no machine); the runtime .java files went through javac. New correction.patch (tree id beside it) and tomorrow.sh. Blocked: waits for a machine.

- 2026-12-29 23:57 java-engineer: design and rows of the looks of Java, no code: design/calls.md "How Java looks at places", checks-of-operations.md section 5 step 1, rows CALLS-1200 to 1234, 1240 to 1242; on T1126 b5e289f98. Patch ~/.cobaltite/patches/batch297/t1118/round4-design.patch, not committed: the tests in crates/cobaltite-java/tests/looks.rs do not exist yet. Tried with run and java of cobaltite.296 (MF and IBM, part with GC). Not shown by it: 1214 with STRING (Java refuses a group with a varying table there; only the IF is in the row), 1215, 1216, 1229, 1232 (by reading), 1242; compiled nowhere. Java of 296 gives other results than the row for 1220, 1221, 1222, 1223, 1225, 1227, 1228, 1230, 1231; run for 1220, 1221 (with marks), 1223, 1225, 1227, 1230, 1231.

- 2026-12-30 00:00 java-engineer: K3 and K4 of it/B297.md in the design: new memory of CBL_ALLOC_MEM in both lists (every program of such a run), `looks_of_routine(&mut self, call: &Call) -> Result<Option<Place>>` of looks.rs for T1009 (library.rs, unit.rs), rows CALLS-1235 to 1239 and 1243. By reading T1009 at 507ad680f and its worktree: cobaltite.296 has no CBL_ALLOC_MEM, so 1235, 1236, 1238, 1239 and 1243 were not tried, nor was 1237. The run/compiled side of CALLS-1220 to 1231 goes to T1125 slice 2 (coordinator). Patch ~/.cobaltite/patches/batch297/t1118/round5-design.patch, against the branch, whole (replaces round 4).

- 2026-12-30 00:07 java-engineer: PM's decision on review 5: K4 is out of this design (one pointer to mf-library-memory.md, "The order of every routine"); rows CALLS-1237, 1238, 1239 and 1243 are out, for T1009; 1235 is `unsettled`. Patch ~/.cobaltite/patches/batch297/t1118/round6-design.patch, whole, replaces round 5. The link to mf-library-memory.md is dead until T1009 is in the tree.

- 2026-12-30 00:18 java-engineer: code begun from round 6 of the design. Two sentences of design/calls.md corrected as the PM said (list of places: numbers BY VALUE of a library routine; title "The order before a routine").
- 2026-12-30 00:46 java-engineer: code and tests written, nothing compiled. code.patch and round7-design.patch in ~/.cobaltite/patches/batch297/t1118. javac of the runtime: no warnings; precheck.py text: nothing found. The expected results of the rows with a description or a short record were compared with `run` of target/debug/cobaltite.296: the same, but for the rows of state defect.

## Time

- 2026-12-29 13:41 → 2026-12-29 14:10 grammar-engineer (ADDRESS OF part, beside T1107, with the waits)
- 2026-12-29 19:33 → 2026-12-29 19:44 java-engineer (11 min for both tasks) (case tables, both tasks of this worktree together)
- 2026-12-29 19:45 → 20:11 java-engineer
- 2026-12-29 20:12 → 20:59 java-engineer (with the pool runs)
- 2026-12-29 21:18 → 21:38 java-engineer (correction, main and the T1133 additions together)
- 2026-12-29 21:42 → 22:02 java-engineer (with T1133, one session)

- 2026-12-29 23:29 → 23:57 java-engineer (design of the looks, with the trials)
- 2026-12-29 23:59 → 2026-12-30 00:00 java-engineer (K3, K4)
- 2026-12-30 00:08 → 2026-12-30 00:46 java-engineer (code of the looks; a stop by the usage limit is in it)
- 2026-12-30 01:37 → 2026-12-30 02:38 java-engineer (code by the rule of round 10, on T1126, with the pool runs)
- 2026-12-30 02:43 → 2026-12-30 02:49 java-engineer (code review 2)
- 2026-12-30 02:50 → 2026-12-30 03:01 java-engineer (review round 3)
- 2026-12-30 03:02 → 2026-12-30 03:05 java-engineer (review round 4)
- 2026-12-30 03:07 → 2026-12-30 03:14 java-engineer (coverage of loop heads)
- 2026-12-30 03:16 → 2026-12-30 03:19 java-engineer (coverage, copybooks)
- 2026-12-30 03:29 → 2026-12-30 03:34 java-engineer (seam with T1009)

## Cases

CALLS-844 to 883 (40 rows), CALLS-884 to 907 (891 to 907 with the correction), CALLS-723, CHK-006 to 009.

Rows: `design/cases/calls.tsv` CALLS-844 to 874 of the worktree. They replace CALLS-723 (to `yes`) and CHK-007 to 009 when the code is there.

Way proposed: a parameter of the first program which is missing is an area without storage which knows its name, so the look at the address which `Cobol.Area` makes already ends the run where its bytes are read or written; no new test at each access. The lines `Cobol.given` stay. By hand are left: STRING (each item only without an overflow), UNSTRING (receivers without a piece, DELIMITED BY with a wrong POINTER), a division or size error (Q read or found though Java does not come to it), CALL with a part. ~/Workspaces/koopa-rs-t1118 has an uncompiled patch for most of it.

What changes in the generated Java of programs which were right before: `main` of a first program loses the block with `Cobol.fail`; STRING, UNSTRING and divisions get other lines only where one of their items is a parameter of the first program. All others stay the same.

Valid programs which must not be refused or change:

- a first program with USING which never comes to its parameters, or only in a branch, AND, OR, WHEN, UNTIL or a phrase which is not evaluated
- the usual test `IF ADDRESS OF T = NULL`, and SET ADDRESS OF T to storage of its own and then every use of T
- LENGTH OF T and FUNCTION LENGTH(T)
- the same program with `[[parameters]]` or `parm`, whole or in part
- the same program called by another one with all arguments, and with fewer
- MF: T passed on to a program which does not use it; GC the same with UCA001
- a file whose FILE STATUS, RELATIVE KEY, ASSIGN or LINAGE is a parameter, never opened
- EXIT PROGRAM GIVING of a parameter (CALLS-730)

Not part of it, stays as it is: a CALL with fewer arguments whose use Java does not find (refused at the translation), the class library which calls programs (CALLS-732), a first program which is called too (CALLS-733). EXEC SQL does not apply: without a description it is refused before.
- CALLS-1100 to 1105: looks at unknown and undefined bytes at places which are not come to (the four programs of review 3 among them)

Looks of Java (design of round 4): CALLS-1200 to 1236 and 1240 to 1242 in design/cases/calls.tsv; WHN-150 to 153, 170, 175 are corrected with its code.

## Result

Written, not proved: c9d05fc3f and correction.patch. Java goes as far as run where the first program has USING and is run without its parameters.

- Cause corrected (crates/cobaltite-java/src/reach.rs, missing.rs): a place in a parameter is looked at before the statement only if control always gets there, else where its operand is evaluated (AND, OR, each turn of STRING and UNSTRING, INTO, FROM and BY of VARYING, after the test of a divisor). An earlier error of the same statement comes first.
- Tests: four new ones in tests/first_without_parameters.rs, with and without a description, MF, IBM and GC; rows CALLS-891 to 907.
- Also lifted: the refusal of a part of a parameter with OCCURS DEPENDING ON.
- Left: SQL, WRITE, SORT and other statements keep the look before the statement; a short parameter after a size error of a power or function is still looked at; a contained program does not check a short parameter of the outer one (older); STRING of a WORKING-STORAGE item with subscript 0 after an overflow is still evaluated early (older). The compiled column of the new rows says "not looked at".

The pool results below are of 32a0876a4, before the correction.

- Green on the pool with this code: `cargo check` of cobaltite-java and cobaltite-cli (no warnings); 15 test binaries of cobaltite-java; three_ways for the programs in ~/.cobaltite/patches/batch297/t1118/three_ways-programs.txt; arithmetic_cases, call_cases, control_cases, file_cases, library_routines_java, strings_cases, table_cases, two_runs of cobaltite-cli.
- Not run: mf_organization, mf_record_locks, micro_focus_prototypes (guide examples) of cobaltite-interp; unspecified (guide on calls) of cobaltite-cli; docs_contents, manual_pages, design_cases of cobaltite-rules; the Oracle suite. Commands: ~/.cobaltite/patches/batch297/t1118/tomorrow.sh.
- Two defects of compiled programs found and registered as rows CALLS-889 and CALLS-890 (found.md).
After review 3 (correction.patch, written, not proved):

- The looks written before a statement: `given_before`, `reach_before`, `there_before` had the rule; `unbounded_before`, `undefined_before`, `unknown_before`, `check_known_places`, `known_places_condition`, `check_known_for_invoke` and `check_given` have it now: a place which can be nowhere (`can_be_nowhere`, unknown.rs) is left to the operand which evaluates it. `check_shared`, `section_functions`, `one_pointer_per_record`, `hostfd_before` needed nothing.
- Limit, told in the guide: Java stops where run goes on for an item with an invalid subscript which STRING (after an overflow) or UNSTRING (a receiver without a piece) does not come to, if it is not in a parameter of the first program.

### Code of the looks (2026-12-30, compiled and run)

In ../koopa-rs-t1118-on-t1126: c39229cb3 merge of refs/join297/3 into T1126; 5bdb132cf newer files of T1126; 2c732db52 the looks. code.patch is against the merge.

- Each operation of MOVE, SET, INITIALIZE and of arithmetic has its looks before it (`begin_operation`); `known` alone gives the turns; `is_placed_late` is gone; `all_looked_at` proves that none is left out.
- Green: looks 11 (1235 and 1236 ignored, waiting for CBL_ALLOC_MEM), first_without_parameters 15, sql, files_and_calls and the other binaries of cobaltite-java named by tests-for.py, three_ways for the programs named, WHN-150 to 153, 170, 175, 270 to 274, 276, 278 in Java.
- The four red tests of first_without_parameters were T1118's: correction.patch had never been compiled. The file is not on main. Causes: a divisor which is the value for all receivers (numbers.rs), `(times)` and `(length of the record)`, and a test which wanted Java to name the item without a number.
- Red with and without this change (joined tree): arithmetic_cases, the_guide_on_numbers and the_table_has_the_cases, call_cases, linkage_part_cases, table_cases, case_tables_name_tests, examples_of_the_guide_on_calls (line 1189).
- Red of T1126: WHN-275 and 277 with RM in run and compiled; WHN-291, where Java gives 20273040 and run 27273040, though the row says that Java refuses.
- 263fa7e23 (branch t1118-seam, on 8264d768c): `looks_of_routine` asks `Cobol.there` in steps 3 and 4.
- d255cacab: the same with copybooks, where a place does not name the copy; t1118/coverage.patch has both commits.
- 7b29daf6c: coverage jacoco takes the place of a phrase for its statement. Found beside it: `--coverage` refuses a program with SEARCH ALL (`Condition::Observed` in `compared_keys`, cobaltite-ir searching.rs), also with cobaltite.296.
- ea45da2f1: the area of a receiver with its own subscript in it is found before the store, for both kinds of marks (CALLS-1370).
- 4ff0d4790: each receiver of a MOVE gets its marks behind its own store, also those of EXEC SQL (CALLS-1370).
- 09b54e1fb: the points of code review 2. New rows CALLS-1367 (SET of several pointers), 1368 (marks of INITIALIZE), 1369 (a compiled program refuses `rest = "unknown"`), all green.
- Changed in the passed design: CALLS-1227 and its line in the guide have Java's words, 'z' is not a number, as Java does not name the item; CALLS-1208 has the head for (i = 1, j = 1; ...).
- The link of calls.md to mf-library-memory.md is dead until T1009 is joined.

## Notes for others

- For .claude/skills/task-work/cases.md: a check written before a statement: a guard before it (`K > 0 AND T(K)`), and an earlier error in the same statement.

## Review 1 (PASS)

T1118 (ADDRESS OF part), 82f3a2169 on 82e4e6451: PASS, nothing holds it up. By reading; I built nothing. Six small programs tried only with main's old binary (run, compile).
- Stops that must stay do stay. Only the addressed place itself is left out (/home/demo/Workspaces/koopa-rs-t1118-295/crates/cobaltite-ir/src/unknown.rs:420); its subscripts are still checked. In Java, `E(I)` with I = 0 stops in `checked_occurrence` and `T(I:1)` with I = 0 in the `Area` constructor (Cobol.java:5146, `checkPart`), so no silent address comes out.
- Same in the three ways: the old binary gives the same for run and compiled in all my trials (NULL at offset 0; E(2) and T(2:1) "there is no address of ..."). The new Java gives the same by reading.
- The changed expectations are right: two follow T0994's words ("a subscript of E is 0"), and the removed line of differences.tsv (address-passed.cbl) has lost its cause, as Java now stops like run.
- Guide: calls.md:239-240, input/sql.md:123 and translation/java.md:154 are there in en, zh and ja.
Notes:
1. The cited pages do not say NULL: HRLHLHPDF620S001 says a surplus parameter must not be referenced, HRLHLHPDF60L is the OMITTED condition. Better: HRLHLHPDF804 (OMITTED is "equivalent to passing a null address"); for IBM, Programming Guide 6.4 p. 567 (address compared with NULL). Both speak of a CALL; for the first program of a run NULL stays our reading, so say so in the row. C2 M0 R6 G0 U6 = 24.
2. ADDRESS OF a later item or part of a missing parameter (E(2), T(2:1)) stops with "there is no address of ...", but the guide says simply NULL. The message has a test only for a LINKAGE record without an address (messages_in_source_encoding.rs:88), not for a missing parameter. One sentence and one case. C4 M0 R6 G0 U6 = 30.
3. CALLS-748 and 749 do not run compiled ("not looked at", "read"); run them with the area's tables in the batch.
- 2026-12-29 16:00 pm: no agent works on it; back to planned for batch 296, what is written stays as recorded above.

- 2026-12-29 19:46 pm: written by the author of T1133 here, not as slice 4 of T1125; the patch in koopa-rs-t1118 may be used.
- 2026-12-29 21:13 pm: 32a0876a4 is reviewed by reading tonight.

## Review 2 (RETURN)

T1118, 32a0876a4 on cf24bf574: RETURN (1 and 2). I read the diff. The new Java was not built or run. `run` and the old Java were tried with cobaltite.296.

1. **A valid program stops in Java, `run` goes on.** crates/cobaltite-java/src/unknown.rs:305 `reach_before` finds every place of a parameter before the statement, also in parts control does not get to. The new `? … : null` (about :332) only covers a position that depends on another missing parameter, not one from WORKING-STORAGE. K = 0, TB with TE OCCURS 3 and T PIC XX are parameters:
   - `IF K > 0 AND TE(K) = 'x'`: `run` shows in / after. Java 296 shows in, then "a subscript of TE is 0", with and without `[[parameters]]`.
   - `IF K > 0 AND T(K:1) = 'x'`: the same, "T(0:1) is not within its 2 characters".
   - `STRING 'abcdef' TE(K)` or `T(K:1) INTO A` (3 characters): `run` goes on (MF, IBM; GC with `[[parameters]]`). Java 296 without a description refused before the first statement (tried with TE(K), MF). The new code no longer refuses and, by reading, stops with the wrong error; 296 does so with a description.
   - The IF defect is older, but it is the task's goal, and the commit newly exposes STRING. `PERFORM VARYING … OR TE(K)`, `PERFORM UNTIL` and `EVALUATE TRUE` were right in 296.
   - Rows needed: subscript and reference modification of the parameter itself, not come to, in AND/OR and STRING; with and without a description. CALLS-869 and 888 only have a missing Q as subscript of a WORKING-STORAGE table.

2. **Another message than `run`, by reading.** missing.rs:320 `there_before` writes `Cobol.there(q)` before anything of the computation, without the `Step`s that `given_checks` has. design/calls.md says such a check does not overtake an earlier error. Results of `run` (MF, IBM):
   - `COMPUTE C = E(K) + Q ON SIZE ERROR` and `DIVIDE E(K) INTO Q`, K = 0: "a subscript of E is 0".
   - `ADD X TO Q ON SIZE ERROR` and `DIVIDE X BY Q GIVING C`, X = "abc": "X does not have a valid number in it".
   - The new Java says "Q is used, but the program was called without it" in all four. The tests have this order only for STRING and UNSTRING (first_without_parameters.rs:102, 136).

**Not to be corrected here**
3. `IF ADDRESS OF T = NULL … STRING T …`: `run` says "T is used, but it has no address", Java by reading "a record is used, but it has no address" (Cobol.java `storage()`; the task log has the case). Text only, no row for STRING. C4 M1 R6 G0 U6 = 32.5.

**No finding**
- CALL passing it on, contained programs, FILE STATUS and SORT, and shares: nothing found by reading. Nothing seen printed or written before a stop; LINAGE's file is told in CALLS-862.
- en, zh and ja say the same. The class library refusal is still in the guide. But "runs on where it does not" (docs/using/calls.md:238, zh and ja too) is untrue until 1 is corrected.
- CALLS-889/890: state `defect`, 7 + 1 lines in differences.tsv, consistent with CALLS-851, 854, 855, 863 and 884. I could not confirm them: my two compiled trials (DIVIDE … GIVING C Q, … REMAINDER Q) failed, at least one because /tmp was full. My scratch folder there is deleted.

Before the batch: tomorrow.sh and the full precheck.sh have not run, so the guide examples, docs_contents, manual_pages and design_cases are unproved.
Proposed line for cases.md: "A check written before a statement: a guard before it (`K > 0 AND T(K)`), and an earlier error in the same statement."

## Review 3 (RETURN)

T1118, review 2 of ddd0459e6: RETURN for one thing (1). By reading; programs tried with `run` and the old Java of cobaltite.296, not with the new Java.
- **Points 1 and 2 of the first review:** the programs named there are met by reading: AND/OR, STRING, UNSTRING and INTO look at a place in its turn, and `there_before` does what comes earlier first. I found nothing else that the correction breaks.
1. **Valid programs still stop, by the other check (missed before).** crates/cobaltite-java/src/unknown.rs:112 `unknown_before` (called at statements.rs:266) is unchanged. It writes `Cobol.known(<place>)` before the statement, also for a place not come to. The guard at :174 helps only if the parameter is missing. MF, K = 0, all parameters given in full by a description; `run` goes on, Java 296 ends with "a subscript of … is 0", and the same line stays in the new code:
   - `COMPUTE C = 1 / K + TN(K) ON SIZE ERROR`, TN numeric in a parameter.
   - `STRING 'abcdef' TN(K) DELIMITED BY SIZE INTO A`; `STRING 'abcdef' DELIMITED BY SIZE W DELIMITED BY TE(K) INTO A`.
   - `COMPUTE C = 1 / K + E(K) ON SIZE ERROR`, E in WORKING-STORAGE: by reading also without a description, as USING alone is enough.
   - So docs/using/calls.md:238 and :241 (zh, ja too) say "runs on" for programs which stop. CALLS-893 has the delimiter only without a description, 900 only alphanumeric items, 904 only the fixed SN(5). Rows needed for these four.
2. **SQL, WRITE, SORT (your question): SQL yes, in a narrow case.** reach.rs:456 looks at all places first. `01 V PIC XX. 01 VB REDEFINES V. 02 VA PIC XX. 02 VN PIC X(4).`, `USING V`, the description gives V = '12': `EXEC SQL SELECT NAME INTO :VN FROM CUST WHERE ID = :K END-EXEC` with sqlcode = 100. `run` shows in / +000000100 / after; Java 296 ends with "VN goes up to byte 6, but the program was called with something of 2 bytes". By reading the new code does the same. It needs a REDEFINES longer than what is given, and no row. It may be a task of its own, with a row of state `defect`: C6 M1 R6 G0 U6 = 38.5 (floor 55: C 6, U 6, R 6).
   - WRITE: none found. `WRITE R FROM W AFTER ADVANCING VN(5) LINES` beyond the bytes, file not open, ends in `run` too, with the same message.
   - SORT: none found. GC `SORT … USING G GIVING F` with the FILE STATUS of F beyond the bytes goes on in both.
Before the batch: nothing of this is compiled; CALLS-891 to 907 say compiled "not looked at".
- 2026-12-29 22:14 pm: no more review; the rows CALLS-891 to 907 and 1100 to 1105 decide after the compile.
- 2026-12-29 22:20 pm: joined with the other written tasks of batch 297 in refs/join297/1 (../koopa-rs-join297); list ~/.cobaltite/patches/batch297.md. Corrections after the first compile go on that tree.

## Review 4 (RETURN)

T1118 on refs/join297/3 (b2e5eb195; 39c0ddfbd, 3230c3158, 1194fab96). By reading; `run` and the old Java of cobaltite.296 were tried, and javac on Java which I edited by hand to the new form.

**(1) Design and case table: RETURN**
1. **Known defects without a row**; they stand only in prose or found.md. Needed, state `defect`:
   - `run` and compiled: `COMPUTE C = 1 / K + E(K) ON SIZE ERROR`, K = 0, while bytes are marked. design/checks-of-operations.md, section 5 step 1 has it as "not yet corrected". Tried with `run`, MF: a parameter with `rest = 'unknown'` ends with "a subscript of E is 0"; with `rest = 'spaces'` it shows in / se / after. CALLS-1100 to 1105 say `run` yes and do not name the marks.
   - Java: `STRING 'abcdef' E(K) INTO A` and `UNSTRING W DELIMITED BY ',' INTO A E(K)`, E in WORKING-STORAGE. docs/using/calls.md tells it; I found neither row nor test.
   - Java: SQL SELECT INTO beyond the bytes given, no row found (found.md:70).
2. **The rule for looks lacks a condition and a case.** design/calls.md ("The first program has no arguments") names `knownIfFound`, but not how a look reads a subscript which is a local variable in Java. No row has a look inside `PERFORM VARYING I` with `E(I)`: see (2).
The renumbering is right: 1106 to 1113 are the old 900 to 907, design/calls.md follows, and no id is there twice.

**(2) Code against design and table: RETURN**
1. **Ordinary programs give Java which does not compile (new with 3230c3158).** crates/cobaltite-java/src/unknown.rs:40 `known_line` and :111 write `Cobol.knownIfFound(() -> … en.e[i - 1] …)`. The variable of a `PERFORM VARYING` which is used nowhere else is a local of the `for`, which a lambda cannot read.
   - Program: `PROCEDURE DIVISION USING T TT`, `PERFORM VARYING I FROM 1 BY 1 UNTIL I > 3 ADD E(I) TO C DISPLAY E(I) IF E(I) = 2 … END-PERFORM`; the same with `TN(J)` of a parameter.
   - Java 296 writes `for (int i = 1; …)` with `Cobol.known(…)`. With these lines in the new form and the runtime of the join, javac gives 4 errors: "local variables referenced from a lambda expression must be final or effectively final".
   - Reach: a first program with USING which has such a loop over a table, with or without a description.
   - By reading the same in undefined.rs:178 and :315 (`definedIfFound`, `definesIfFound`: IBM, also without USING) and in `check_unknown` (unknown.rs:61; calls.rs, EXEC SQL).
   - For the lambda of EXEC SQL the translator already keeps the subscript in a local of its own (`kept_index`, places.rs:304). That alone is not enough here: the subscript would be evaluated outside the `try`, and in a condition no declaration can stand before it.
   - Tests needed: a statement, an IF and an UNTIL in such a loop, for a WORKING-STORAGE table and a parameter; one IBM program with undefined bytes.

**Points of my last review**
- Point 1 (`unknown_before`): the four programs are met by reading, with rows 1100 to 1103 and tests, but only through the lambda above.
- Point 2 (SQL): not corrected, as agreed; only the row is missing.
- Later joins: reach.rs, texts.rs and areas.rs changed for parts which go beyond an item of LINKAGE (`Cobol.behind`). I found nothing there that breaks T1118. I did not review those tasks themselves.

Proposed line for cases.md: "Java: a lambda written around a place: inside `PERFORM VARYING`, where the subscript is a local variable."

## Cause of the returns (pm, 2026-12-29 23:04)

Three returns, each for the correction of the one before: the look before a statement was changed place by place in the generated text, and no design said how a look evaluates its subscripts (order, bounds, Java locals, conditions). So: design first, one mechanism for all looks (known, defined, SQL, calls), its rules for subscripts, and a row for each kind of place (statement, IF, UNTIL, loop local, parameter, WORKING-STORAGE). No code before its pass.
- 2026-12-29 23:29 pm: section 6 of design/evaluate-when.md (3d50e85df) passed; T1118 back into batch 297: both join in one batch, as each names rows of the other

## Review 5 (RETURN)

T1118, code of the looks: **RETURN** (design 1 and 2, code 2 and 3, guide 4). By reading; the programs in 2 were tried with `run` and Java of cobaltite.296, the new Java was not built.
1. **Your question: `known` should answer it, `is_placed_late` goes.** The passed pages contradict each other: calls.md "At a turn" says `known` alone decides, evaluate-when.md section 6 says `Before` for every `Unasked` statement. `Unasked` only means that nothing is held, so the operand is found at its turn, and `operands()` already lists Compute and Divide.
   - Code: cobaltite-ir/src/when.rs:558 `.filter(|s| s.is_asked() || *s == Statement::Arithmetic)`; `wanted` stays. Drop `|| self.is_placed_late(..)` at looks.rs:688 and the function at reach.rs:49. `can_share` (used by `known`) must find at least what `can_touch` finds.
   - Page: the `Unasked` line of the section 6 table becomes "ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE: as the lines above, by the finished operations; other `Unasked` statements: `Before`". Add WHN rows with unit tests of `known` for `ADD 1 TO K TN(K)`, `COMPUTE I TN(I) = 5` and a REMAINDER whose subscript is the quotient.
2. **Statements of several operations get no turn, without a word (looks.rs:672-675, `is_told`).** The page's rule has no such exception, and there is no row, "Not yet" line or guide text.
   - GnuCOBOL, wrong result: `ADD CORRESPONDING A TO HE(X OF HE(1))`, A = 1 1, `parm = "12"`. `run` stops with "Y goes up to byte 6 … 4 bytes"; Java 296 adds beyond the bytes given and goes on. `known` answers `Turn` here; the new code drops it.
   - MF, IBM, GC, a valid program stops: `INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 1`, I = 0, `parm = "1234"`. `run` goes on; Java 296 (run with IBM) ends with "a subscript of X is 0".
   - Correct both, or give each a `defect` row, a "Not yet" line and a guide line.
3. **Not joined with T1126, more than the missing `known`.** The patch fails there in 13 files (reach.rs does not exist there). Both define `looks_before` (other parameters), `Translator::moving` (other type) and a struct `Looks`; T1126's `begin_part` calls the looks part by part for `Filled`, this patch once per statement. By the text alone the `Filled` order (WHN-154 to 159, 169) can be lost. Hand over the patch on T1126. There WHN-150 to 153, 170 and 175 go from `defect` to `ok`, with their tests and evaluate-when.md section 11.
4. **Guide: the differences from `run` are not told (docs/using/calls.md:228-232, zh, ja).** It says Java stops "at the same statement and for the same reason", untrue for CALLS-1220, 1223, 1225, 1227, 1230, 1231 and 1236. The table row for a subscript the statement does not get to even says "runs on, as with `cobaltite run`", but with `rest = "unknown"` `run` stops at `COMPUTE C = 1 / K + E(K) ON SIZE ERROR`. Needed in three languages: a "not yet" paragraph saying `run` and compiled programs are the ones to be corrected, both messages, the remedy, and a tested example.
5. **CALLS-1235/1236 need T1009** (`CBL_ALLOC_MEM`, `tracks_unknown` with `world.allocates`). Only the task's Result says so; `depends` names T1126 alone, so `looks_at_new_memory` is red before that join.
6. Small: CALLS-1208 says both variables are fields, but no test asserts it. `definedWithZeroIfFound` has no row. calls.md says no other code writes a look, but calls.rs:1934, library.rs:196 and files.rs:1087 do.
**No finding:** borrows and types of looks.rs and its callers; the order undefined, known, given, reach, unbounded, with HOSTFD first; looks at a turn stand behind the store before them, also with ON SIZE ERROR and REMAINDER; loop variables in lambdas; nothing is shown before a stop. Every row has its test, but for 1215, 1221, 1222, 1229, 1232 and 1242, which may have none. The four new guide rows are alike in en, zh and ja.
For cases.md: "A rule for the receivers of one operation: the same statement as several operations (CORRESPONDING, INITIALIZE)."

## Review 6 (RETURN)

T1118 round 8 and T1126 `known`, design: **RETURN** (points 1 to 3 block). Tried with `run` and Java of target/debug/cobaltite (today's Java); compiled programs and the new Java not tried.
1. **SET staying `Before` is right for the place, wrong for `Look::Bytes`** (missed before). calls.md rests on "says nothing of a place which it does not find", but the old place can be found. TN(1) known, TN(2) not: `SET K TN(K) DOWN BY 1` with K = 2, and `SET K E(TN(K)) TO IX` with K = 2, IX = 1: `run` goes on (MF, GC), Java stops for TN. `SET K TN(K) UP BY 1` with K = 1: `run` stops for TN; Java GC goes on without a word, MF says `'' is not a number`. The bytes need the moment of their own operation too (by `known` or at `is_looked_at_there`). Add rows; CALLS-1247 has none of this.
2. **The sender of a later pair has no row, and calls.md does not say who looks at it.** It gives the sender a turn only where GnuCOBOL reads it again for each receiver, but `of_sent` answers `Turn` here too. GC, HE in a parameter, `parm` gives one group, GA = Q1 Q2 = 1 0: `ADD CORRESPONDING HE(Q1 OF GA) TO GA` ("12") and the same MOVE ("22"): `run` stops with "Q2 goes up to byte 6 … 4 bytes", Java goes on and shows 20. The new code takes a sender only for MOVE (looks.rs:679). Write: a sender with a `Turn` is looked at before receiver 0 of its operation. Add WHN and CALLS rows for ADD and MOVE.
3. **INITIALIZE: only half of the difference is told** ("Not yet", CALLS-1245, guide en, zh, ja). Java also goes on where `run` stops: `INITIALIZE I X OF HE(I) REPLACING NUMERIC DATA BY 4`, I = 1, `parm` "12": `run` "X goes up to byte 9 … 4 bytes", Java shows 412 and has written beyond the bytes given. It needs a row, the "Not yet" line and the guide with this message. The remedy (two statements) runs in both.
4. **Guide, INITIALIZE says `GC` only.** Until T1137 (batch 298) MF does the same in both directions (tried). Name MF, IBM, ISO 1985 and RM too, or join T1137.
5. **Guide, `COMPUTE C = 1 / K + TN(X)`** names MF and IBM only. `run` with GC stops too, with "a subscript of TN is 10, and has to be from 1 to 3", where Java by the design goes on. Add GC there and in CALLS-1223.
6. Small: the SUBTRACT of CALLS-1244 gives 2223 with the old subscript too, so it proves no turn. WHN-274 has one state for two answers: with this page MF and IBM are right (`Filled`), only GC stays `defect`; split it, and section 11 with it. The new zh and ja headings lack the `<a id>` which their neighbours have.
**In order:** for arithmetic the two pages now say one thing, and I found no other sentence against it. `can_share` finds at least what `can_touch` does (read; parts which leave their item come with the joined `extent`). `run` gives the results of WHN-270 to 273, WHN-274 GC, CALLS-1231 and 1243 to 1245, 1247, 1248, and Java today fails as the rows say. MF of WHN-274 (23) is right by hand. Both messages and remedies are alike in en, zh and ja. Not tried: CALLS-1246, the program of 1249 as printed (its COMPUTE stops so in `run`), and IBM for most rows.
For cases.md: "The old place of a receiver is found but not known, the new one is known, and the reverse"; "the sender of a later pair".

## Review 7 (RETURN)

T1118, code 2c732db52: **RETURN** (code 1 and 2, guide and texts 3 and 4). By reading. The programs were tried with `run` and Java of target/debug (Dec 29, older than this commit) and compiled with an older build (cobaltite of 02:17, library of Dec 28). The new Java was not built.
1. **SET with several pointers gets no turn, without a word (missed before).** It is one `Operation::Point { to: [..] }`. `known` lists its receivers (when.rs:318), but `receivers()` (looks.rs:141) gives none for `Point`, and `point_to` (pointers.rs:304) never calls `shares_late`. `all_looked_at` does not see it. GC, and MF with NOP64: `SET Q1 TP(N + 1) TO NULL`, N PIC S9(9) COMP-5 redefines Q1, N = 3, `parm` of 14 characters. `run` shows null, set. Today's Java stops with "TP goes up to byte 40 … 16 bytes" (MF: 24), and the new lines stand at the same place. Correct it and add a row, or refuse it with a "Not yet" line.
2. **The marks of INITIALIZE are forgotten after the statement, not at their operation (undefined.rs `undefined_after`, `Fill`; missed before).** calls.md "At a turn" wants `defines` behind the looks and no exception for INITIALIZE. IBM, READ of 3 bytes into 6, I = 2, `INITIALIZE T(I) I`: `run` goes on, today's Java stops with "a subscript of T is 0"; the new code writes the same line. If I ends as a valid number, the marks of the wrong item go. `carry` for REPLACING BY an item also stands at the end (by reading). Needs a row.
3. **The guide is wrong about compiled programs (calls.md:267 and the table, zh, ja; same claim in design/calls.md "Not yet" and checks-of-operations.md step 1).**
   - They refuse `rest = "unknown"` at the start: `not supported in compiled programs: …` (native/src/described.rs:329; tried with MF, IBM, GC). So they give none of the messages of the column "`run` and compiled programs". My first review asked for that wording; that was my error.
   - The late sentence "stops at the first statement of the table also without such bytes" is bent to the output, and false. `COMPUTE C = 1 / K + E(K)`, compiled, shows size error and after, both without a description and with `rest = "spaces"`. Write what they do, with a compiled test. New memory of `CBL_ALLOC_MEM` in compiled programs: not tried.
4. **The three new lines of differences.tsv give a false cause.** By their hashes all three are the second statement, `1 / K + TN(X)` (MF, IBM, GC), not one with a subscript 0. Compiled, it ends with "T is used, but the program was called without it". Use the cause of the lines above them.
5. Small: 8 rows of CALLS-1243 to 1366 and 26 of WHN-150 to 278 are `ok` but still say what Java does "today"; that is now false.
**No finding:** CALLS-1227 and 1208 are right, not bent. Each operation of MOVE, arithmetic, CHECKDIV"ACOS" and SET of numbers has its looks before it, bytes first, the sender before receiver 0; `known` alone gives the turns; other statements are outside by the page. The three corrected defects are right. Without USING there are no looks, and loop variables read by lambdas are fields. The four red-test causes fit the code. Apart from 3, en, zh and ja agree.
For cases.md: "One operation with several receivers of another kind (pointers)"; "what a statement does to marks after it, when it changed the subscript"; "a claim about compiled programs is tried with a compiled program".
Scratch: /tmp/claude-1000/s/880630107846/scratchpad/t1118r (n.cbl, b.cbl, g1.cbl, g6.cbl, h.py).
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
