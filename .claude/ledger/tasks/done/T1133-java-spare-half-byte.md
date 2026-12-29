---
id: T1133
title: Java: a COMP-3 item with an even number of digits has a spare half byte, which run reads as one more digit and Java stops at
short: Java：COMP-3 偶数位的多余半字节
state: merged
priority: high
size: M
estimate_h: 8
owner: java-engineer
worktree: ../koopa-rs-t1133-java-usings
branch: t1133-java-usings
depends: []
claims: []
progress: 100
batch: 297
updated: 2026-12-30 03:13
---

## Brief

run reads the spare half byte of a COMP-3 item with an even number of digits as one more digit; Java stops with '12345 has more than 4 digits'. Program: apps/cobaltite-cli/tests/policy_of_file.rs numbers_uar020_uar022_hrlhlhclanu942_hrlhlhdpf60rs005 (three_ways #d2c66c63, line in differences.tsv to be removed). Places: find_filled (filled.rs), field_type (numbers.rs), Cobol.fromPacked in crates/cobaltite-java/src. Changes generated code of programs with COMP-3 in LINKAGE. Details: T1125 log.

## Log

- 2026-12-29 19:44 java-engineer: case table written, no code (progress 15: step 1 of code, tests, docs). NUM-594 to 616 in the worktree, not committed. Program #d2c66c63 runs by the rules of IBM in three_ways (no dialect is found in its text), not MF: for MF the three agree (UAR020). cobc 3.2 measured (default, -O2, -debug, -std=ibm, mf, rm): 2345, not 12345 as run has for GC. Programs: ~/.cobaltite/patches/batch297/t1133/gc/.
- 2026-12-29 19:45 java-engineer: PM decided: the way of the rows; a point like UAR020 for IBM, RM and ISO, refused by default, after the web search; GC as cobc 3.2 in all cases (NUM-600 to 602 too); NUM-612, 613 belong here. Search begun.

- 2026-12-29 20:11 java-engineer: table completed for points 1 to 9 of the review: NUM-594 to 641 (48 rows), GC rows measured with cobc 3.2 (programs h, i, j); search recorded in docs/evidence/README.md. No code. Patch: rows.patch in the same folder.
- 2026-12-29 21:10 java-engineer: code, tests and docs of the passed table written as a patch, the Rust part NOT compiled and no Rust test run: ~/.cobaltite/patches/batch297/t1133/t1133.patch (applies on 32a0876a4). Tomorrow: merge main after batch 296, apply it with --3way, then tomorrow.sh <machine> in the same folder.
- 2026-12-29 21:38 java-engineer: patch brought onto main of batch 296 and T1118 with its correction; NUM-612 has a test and a row (PHV-268), GC receivers with P are measured with cobc 3.2 and in the table. NOT compiled, no Rust test run (no machine); javac took the runtime files. Blocked: waits for a machine.
  - After T1118 is applied: `cd /home/demo/Workspaces/koopa-rs-t1133-java-usings && git apply --index ~/.cobaltite/patches/batch297/t1133/t1133.patch` (53 files), then `~/.cobaltite/patches/batch297/t1133/tomorrow.sh <machine>`, which writes crates/cobaltite-java/src/Unspecified.java and design/cases/move-arithmetic.tsv on the machine; copy both back, then `tomorrow.sh <machine> tests`.
  - Commit with a `Changed-results:` line for each program which results_of_run names.
  - t1133-on-32a0876a4.patch is the old patch, not to be used.
- 2026-12-29 22:02 java-engineer: points 1 to 8 of review 1 done in a new t1133.patch (58 files, on the tree of T1118 with its correction). NOT compiled, no Rust test run (no machine). The GC cases were run with cobc 3.2; javac took the runtime, gc/RuntimeCheck.java has 0 differences. Blocked: waits for a machine.
- 2026-12-29 22:13 java-engineer: GC comparisons narrowed as the PM decided; new t1133.patch, tomorrow.sh. NOT compiled, no Rust test run. All 54 x 54 pairs of packed integers of up to 18 digits measured with cobc 3.2 (47628 comparisons, also -O2, -debug, -std=ibm, mf): only COMP-6 with the same odd digits counts the half byte (gc/cmp3/).
- 2026-12-29 22:17 java-engineer: after review 2: MAX(T(ALL)) refused before the run (NUM-678; 679 runs); the GC rule which stays for the JVM is a limit in design/policy-at-run-time.md and docs/translation/java.md, as `run` cannot tell a new run from a CALL. New t1133.patch, tomorrow.sh, commit-message.txt. NOT compiled.
- 2026-12-29 23:10 java-engineer: design after review 3, against refs/join297/3: ~/.cobaltite/patches/batch297/t1133/round3/design.patch (NUM-680 to 687, PRT-035 to 041, move-arithmetic.md, policy-at-run-time.md, execution.md, guide and java.md in 3 languages). Code apart, not compiled in Rust: code.patch in the same folder (goes after design.patch). PRT-041 is without a CALL: every CALL of RM/COBOL is refused (URR042). The rows PRT-036 to 038 and 041 name tests which are in code.patch, so design.patch alone would make `design_cases` red: commit both together.
- 2026-12-29 23:23 java-engineer: round 4, patches against refs/join297/3: ~/.cobaltite/patches/batch297/t1133/round4/design.patch, then code.patch (they replace round3; not compiled in Rust, commit both together). RM: Java `no` in NUM-610, 636, 637; the same programs with ASCII signs by tests/rm_ascii_signs.toml are NUM-688 to 690; PRT-036 to 038 and 041 use such rules. check, lint and graph: two tests in check_for.rs, a statement for each group in both design pages. Sources of the GC rows as `measured: <file>`.
- 2026-12-29 23:23 java-engineer: each program NUM-594 to 690 was tried with `run` and `java` of cobaltite.296. All are translated to Java but NUM-610, 636, 637 (RM signs) and 663 (SORT of a table), which the rows have as `no`. The old binary shows the expected result in run and Java only for NUM-605, 609, 615, 621, 641, 643, 653, 666, 667, 669, 679, 686, 689, 690. For all others it shows that the program is accepted, not the new result, as the rule is new (296 has no UAR027). So it is with PRT-035 to 038 and 041 too.

- 2026-12-30 01:38 java-engineer: review 6, points 2 to 5 corrected in unit297-numbers: 2c9875486 (items with P into `checked`; UAR020 and UAR027 as literals; guide test; PHV-405) and 451cc81da (NUM-629 split, NUM-691 is the defect of T1168). arithmetic_cases NUM-375, 380, 594 to 691: 99 of 99; guide, unspecified, policy_of_file, three_ways of the changed programs green. Red and not of this task: design_cases for PHV-407 (T0913); precheck `results` for 12 programs of T0922 without a line.
- 2026-12-30 01:43 java-engineer: code review points 1 and 2 done: guide (en, zh, ja) names the step of PERFORM VARYING, NUM-692 to 695; 6 of 6 cases, guide test, three_ways 4 of 4 green.
- 2026-12-30 02:53 java-engineer: red of three_ways in batch297a (move-to-itself packed-unsigned with spaces): Java's movedPacked did not test the number; corrected on batch297a with NUM-696 to 699. Not corrected, seen by hand: MOVE of an unsigned COMP-3 with sign C to itself gives F in run, cobc 3.2 keeps C.

## Time

- 2026-12-29 19:33 → 2026-12-29 19:44 java-engineer (11 min for both tasks) (case tables, both tasks of this worktree together)
- 2026-12-29 19:45 → 20:11 java-engineer
- 2026-12-29 20:39 → 21:10 java-engineer (up to 20:59 beside T1118)
- 2026-12-29 21:18 → 21:38 java-engineer (beside T1118)
- 2026-12-29 21:42 → 22:02 java-engineer (with T1118, one session)
- 2026-12-29 22:03 → 22:13 java-engineer
- 2026-12-29 22:16 → 22:17 java-engineer
- 2026-12-29 23:04 → 23:10 java-engineer
- 2026-12-29 23:14 → 23:23 java-engineer
- 2026-12-30 01:18 → 01:38 java-engineer
- 2026-12-30 01:40 → 01:43 java-engineer
- 2026-12-30 02:48 → 02:53 java-engineer

## Cases

NUM-594 to 690 without 612, PHV-268 (which is NUM-612), PRT-035 to 041.

Rows: `design/cases/move-arithmetic.tsv` NUM-594 to 616 of the worktree.

The brief takes 12345 of run as right. No page and no measurement has it: cobc 3.2 leaves the half byte out in every use but MOVE between COMP-3 items and ADD or SUBTRACT on the item itself; IBM calls bits not zero there "unexpected program behavior". So the rows correct run and compiled programs too, and Java does not get one digit more.

Generated Java, by the way chosen:

- Rows as proposed (GC by cobc, others a point): fields and expressions stay as they are, only `Cobol.fromPacked`, `Cobol.isPacked` and the reader of `CobolDescription.java` change, and IBM gets one line in `main` for the point, as MF has. MOVE between COMP-3 items and ADD and SUBTRACT of GC need a call of their own where the sender or the item has an even number of digits and can get other bytes. No cost otherwise.
- As the brief has it (Java reads 12345): every even COMP-3 item in LINKAGE, REDEFINES, a record which is read, EXTERNAL, a group which gets characters, or at an address gets one digit more in `field_type`. 18 digits become 19 and the field a BigDecimal instead of a long, which is slower; sums and products near 9 and 18 digits go from int to long and from long to BigDecimal, and stores get a `%` and the note on lost digits.

Valid programs which must not be refused or change:

- an even COMP-3 item whose unused half byte is zero, wherever it is, with the same generated Java
- an odd COMP-3 item, COMP-6 of RM
- X"12345F" only moved with its group, compared as a group, written, or passed on BY REFERENCE
- a store into such an item: it sets the half byte to zero
- a parameter 9(5) COMP-3 given to 9(4) whose first digit is zero
- MF: COMP-3 as it is, with UAR020 at each level (NUM-375, NUM-380, PRT-022); COMP-6 with an odd number of digits is not unchanged, it stops with UAR020 (NUM-640, 668)
- NUM-650 to 669 (review 1; 596 without its packed comparison): 650 to 655 comparisons refused, 656 those which are not, 657 to 663 keys of SORT, MERGE and a table, 664 to 667 IBM with READ and SORT, 668 and 669 NUMERIC of MF COMP-6. PHV-405 instead of PHV-268.
- NUM-650, 653 to 655 run now; NUM-670 to 677 new (670 to 673, 675, 676 refused, 674 and 677 run).

## Result

Written, not compiled (but for the Java runtime files, which javac took; gc/RuntimeCheck.java compares them with 45 or so values measured with cobc 3.2, 0 differences). Not committed.

- One patch, not two: `t1133.patch`. Split into A and B only if the review wants it.
- The GC cases (NUM-594 to 606, 614 to 635, 641, 642) have the results which cobc 3.2 gave for the same programs (gc/gc.txt, go.py, go.txt). The other cases (607 to 611, 613, 636 to 640, 643) have what the pages or UAR020/027 say, and have never been run.
- The rows in design/cases/move-arithmetic.tsv are not in the patch: `COBALTITE_WRITE_CASES=1` writes them from the cases. The reviewed ones are in rows-reviewed-tables.patch.
- Corrections of the second review: 606, 626 (own case 642 for BINARY-LONG UNSIGNED), 639, 641 (ISO 1985 as 643).

Open:

- RENAMES of such an item is not in NUM-614.
- GC, a receiver with P at the end of its PICTURE (9(4)P COMP-3): what cobc 3.2 does depends on the amount, so the run ends with a message where the half byte is not zero, or with a size error phrase and a sum which does not fit (NUM-645 to 649; NUM-644 is right). P at the front was right.
- GC, a half byte of A to F with a phrase, ROUNDED or a large addend: cobc gives numbers without a meaning; the run ends with "this is not a valid number".
- `Changed-results:` lines for the commit message: from results_of_run.
After review 1, point by point:

- 1, 5: the guide has a section of its own with programs, messages and remedies for IBM, MF and GC; `the_guide_on_numbers_hrlhlhpdfa02` runs them (26 blocks).
- 2: `Number::order_of_keys`, `Cobol.keyWithHalf`: the half byte counts in keys, one rule for all measured rows (gc/sort/).
- 3: GC comparisons of two packed integers of up to 18 digits run, without the half byte. Refused where one has a digit there: decimals or P, over 18 digits, COMP-6 with the same odd digits, and ABS, MAX, MIN, MEAN, MEDIAN of a packed item (cobc counts there even for integers; found with this measurement). One rule for run, compiled and Java: crates/cobaltite-ir/src/unused_half.rs. The remedy `N = P + 0` of the version before was wrong (cobc takes `* 1`, and `+ 0` in some programs, as the item): it is a MOVE to a DISPLAY item now.
- 4: `Cobol.unusedHalf == null` refuses; GC sets `leavesOutUnusedHalf`; `run` of the first program tells the rule if `main` did not. Test `unused_half_byte_without_main_uar020_uar027` (IBM, MF, GC).
- 6: MF is not unchanged: COMP-6 with an odd number of digits stops with UAR020, also at NUMERIC. For the commit message.
- 7: NUM-664 to 667. 8: docs/translation/java.md. 9 (speed) left.

## Notes for others

- 2026-12-29 19:46 pm: step 1 read. Decided: the way of the rows (run and compiled corrected too, Java not widened); IBM, RM, ISO a registered point like UAR020, refused by default, once the web search is recorded; GC as cobc does in all cases, ADD/SUBTRACT and MOVE to the same description too; the second reader of CobolDescription.java (NUM-612, 613) belongs to this task. Estimate 8 h.
- For .claude/skills/task-work/cases.md: a byte pattern called invalid: can a valid statement of the dialect (ADD past the picture) produce it?
- 2026-12-29 21:13 pm: the patch is reviewed after its first compile; NUM-612 needs a test and a row first.
- 2026-12-29 21:42 pm: PHV-268 is taken by T0913: the row and case are PHV-405 in t1133.patch (old copy t1133-phv268.patch).
- For .claude/skills/task-work/cases.md: a value rule for odd bytes: also SORT/MERGE keys, and comparison with the same description and with another scale.

## Review 1 (RETURN)

T1133 at afd069fb0: **RETURN**. By reading only, nothing compiled. I ran cobc 3.2 and `cobaltite.296`; my programs are deleted.

**Confirmed, correct in this task**
1. **An existing test will panic.** apps/cobaltite-cli/tests/arithmetic_cases.rs:549 (`the_guide_on_numbers_hrlhlhpdfa02`) destructures exactly 20 code blocks of docs/using/numbers.md. The patch adds a 21st in en, zh and ja and leaves the .rs file unchanged. So the "tested" GC example is run by no test (NUM-620 is a similar program), and it lacks IDENTIFICATION and DATA DIVISION.
2. **GC SORT keys: wrong order, and a regression.** cobc counts the half byte in a COMP-3 key; crates/cobaltite-runtime/src/sorting.rs:63 uses `Number::get`, which now drops it.
   - Keys X"12345F" (A), X"02346F" (B), X"02344F" (C): cobc and 296 give C B A; by the new code C A B. Table SORT: cobc also puts X"12345F" last.
   - Valid program: N 9(4) COMP-3 at 9999 released, then twice ADD 1 and released. cobc: 9999, 0000, 0001. 296, and the new code by reading: 0000, 0001, 9999.
   - Java's sort key uses `Cobol.fromPacked`, so the same. No SORT case exists; MERGE not measured.
3. **GC comparison of packed items is not always "left out".** NUM-596 has only operands without decimals. In cobc:
   - N = 9999, ADD 1, then `IF N = V` with V 9(4)V9, S9(4)V9 or 9(6)V99 COMP-3 of zero is false (N > V for 9(4)V9). It is true for 9(5) COMP-3, zoned 9(4)V9 and a literal.
   - COMP-6 9(3) X"1234" against another 9(3) COMP-6 of 234, or a 9(3)V9 COMP-6, is not equal; against 9(4) or 9(5) COMP-6, COMP-3, zoned or a literal it is.
   - The new code finds all of these equal. "Reading: left out (measured)" in compatibility/execution.md (3 languages), design/move-arithmetic.md and the UAR027 note must change too.
4. **Java without `main` loses the refusal silently.** Cobol.java:4258: `unusedHalf == null` now means "GnuCOBOL, leave it out", and only `main` sets it (procedures.rs:1283). An IBM, RM, ISO or MF program started by Java code (docs/translation/java.md:720 supports this) reads X"12345F" as 2345 with no message; before, it stopped. Null must not mean accepted: let GC set its rule, or set it at the program's start as `Cobol.describe` does. Needs a test.
5. **Guide: the GC example alone is not enough.** The IBM/ISO/RM row stops programs that run today, and the MF COMP-6 row is new too. The project rule asks for the message, the setting and a tested example. Add one IBM program with the UAR027 message, `--unspecified UAR027=unguaranteed` and the remedy, plus a variant for MF COMP-6. The GC `P` row needs its message tested as quoted.
6. **MF is not "unchanged":** odd COMP-6 now stops (UAR020). The rows say so; `Affected` and the commit message must too. NUM-640 has only the MOVE: add IS NUMERIC for MF COMP-6 (`refuses_unused_half` is new there).

**Missing cases (no defect found)**
7. IBM: READ, then group MOVE, then use; SORT with such a key; both also with half byte zero. For MF, 296 stops at the use, not at READ, in run and Java, and at the SORT before the output file exists. IBM takes the same path, but no row pins it.
8. docs/translation/java.md:805 (zh, ja too) says NUM-594 to 643; the cases go to 649. design/cases/move-arithmetic.tsv and Unspecified.java are not in the commit; both must be generated and committed with it.

**Can wait (C M R G U)**
9. Speed: each small GC ADD to even COMP-3 reads the item again and computes with `Exact` (number.rs, `add_with_half`), also when the half byte is zero and the sum fits. Not measured. 2 0 4 0 2.

**Checked, nothing found**
- Half byte zero: no path refuses it for IBM, RM, ISO or MF. SPACES, LOW-VALUES and HIGH-VALUES stay "not a number", not the point.
- Compiled: inline code takes only odd COMP-3, the rest goes to the runtime; `cbl_store` passes the new bits; meta VERSION is raised.
- Refusals come at the reading statement, before a store. UAR027 has default and `unguaranteed` cases; `measured` has no value, so it refuses (not tested at its place).
- GC ADD/SUBTRACT: 12 more forms in cobc (signs C and F kept, below zero, 9P addend, SUBTRACT 1 2, -0) agree with the code by reading.
- Ids: UAR027, NUM-594 to 649 and PHV-405 are free on main, in the other worktrees and in the other tasks' patches.

Proposed line for cases.md: "A value rule for odd bytes: also SORT/MERGE keys, and comparison with the same description and with another scale."

## Review 2 (PASS)

T1133, second review at ccec2a517, by reading (nothing compiled): **PASS**, on condition that the first compile and the tests are green. I found nothing that the corrections break.
- **1, 5 met:** 26 code blocks, the same in en, zh and ja, and 26 names in arithmetic_cases.rs:552. The test covers IBM, MF, MF COMP-6 (also NUMERIC), the remedy, and GC with both quoted messages.
- **2 met:** `order_of_keys` and `Cobol.keyWithHalf`, NUM-657 to 663 (table SORT stays refused in Java, listed). NUM-657 and 658 agree with my cobc runs.
- **3 met by your rule**, in all three ways, after both numbers are read. I ran cobc again: 9(4) COMP-3 after ADD past its picture, against COMP-3 of 2, 5 (signed) and 18 digits and COMP-6 of 3, 4 and 5 digits, leaves the half byte out in each.
- **4 met:** nobody told = refused (Cobol.java:4528); `run` tells the rule (procedures.rs:763); the test covers IBM, MF and GC. Doubt, not run: Java code that starts a GC program and then an IBM or MF one in the same JVM keeps the GC rule (`knowsUnusedHalf`), so the second reads 2345 without a word. A line in design/policy-at-run-time.md is enough.
- **6 met in cases** (NUM-668, 669); `Affected` and the commit message must still say that odd COMP-6 of MF now stops.
- **7 met:** NUM-664 to 667.
- **8 half met:** the docs are right, but design/cases/move-arithmetic.tsv has no NUM-6xx row and Unspecified.java no UAR027. Both are generated on the machine (tomorrow.sh) and must be in the same commit.
- **`MAX(T(ALL))`: yes, refuse it, before the run.** cobc 3.2 does not compile it ("unexpected ALL", 8 `-std` values tried), so no program that cobc takes is lost. One GC-only check at crates/cobaltite-ir/src/conditions.rs:1307, before `Condition::Numbers` is returned, serves run, compiled and Java: a packed item compared with one of the five functions whose `Given::Every` item is packed with an unused half byte. Then crates/cobaltite-ir/src/unused_half.rs:42-43 goes, plus one case and a line in the guide. I would put it into this task, as it is a result without a word; after it only that case needs a look.
- 2026-12-29 22:20 pm: joined with the other written tasks of batch 297 in refs/join297/1 (../koopa-rs-join297); list ~/.cobaltite/patches/batch297.md. Corrections after the first compile go on that tree.

## Review 3 (RETURN)

T1133 at aed0d1303, by reading, nothing compiled. I read everything that differs from ccec2a517. Points 1 and 2 are small, but "go with changes" is a return.

**(1) Design and case table: RETURN**
1. **A row is missing:** the refusal with ALL inside a nested or second argument, e.g. `N = MAX(FUNCTION SUM(T(ALL)) U(ALL))`, T and U both 9(4) COMP-3. design/move-arithmetic.md:138 already covers it; no case does, and the code fails it (point 3).
2. **design/policy-at-run-time.md:43, "its `main` tells its own", is not true after RM.** `microFocusNumbers` (Cobol.java:4282) does not reset `unusedHalfIsNumeric`. So an MF program started by its `main` after an RM one in the same JVM takes X"12345F" as NUMERIC without UAR020. Reset it in what `main` calls, not in `microFocusNumbers` itself: `pointsOfNumbers` calls that for RM too. Or tell this limit as well.
- Right: the limit GC then IBM/MF in one JVM (design, and docs/translation/java.md in 3 languages); NUM-678 and 679; PHV-405, with no id twice in the join. design/cases/move-arithmetic.tsv still has no NUM-6xx row and Unspecified.java no UAR027: both are generated in loop 3, same commit.

**(2) Code against them: RETURN**
3. **A result without a word is still possible.** crates/cobaltite-ir/src/unused_half.rs:52-57: `every` goes into any function and gives only the first ALL item it finds; line 64 then drops it if it is not among the compared ones. In the example it finds T (inside SUM), so U is not refused, and at run time only U(1) is looked at. With N = 2345 and U(2) = X"12345F" the program says "same". `cobaltite.296` runs this form, so it can be reached. Correction: take from `compared` the places that come from `Given::Every`, e.g. let `sources` mark them, instead of searching a second time.
4. **docs/dialects/compatibility/execution.md:529 (zh and ja :401)** says for all these comparisons "The run stops at the comparison". With ALL it is refused before the run, as the guide says. Add half a sentence.
- Right: the check is for GC only, at the one place where such comparisons are built (conditions.rs:1307), so it serves run, compiled and Java. Zoned items, tables with an odd number of digits, and SUM alone still run (NUM-679). The guide has the remedy in 3 languages.

The next round needs only these four places and the new case.

## Review 4 (RETURN)

T1133, 4th review, by reading. Both patches apply on refs/join297/3, design first. Nothing compiled. Trials with cobaltite.296.

**(1) Design and rows: RETURN. (2) code.patch: RETURN (tests only; I found nothing wrong in the product code).**

My four points of review 3 are met: rows added, false sentence on `main` corrected, `counted` shared by `refused` and `compared`, execution.md in three languages. RM stays NUMERIC, as `pointsOfNumbers` changes only the decision.

**Confirmed**
1. **Java does not translate RM/COBOL with its own settings, so the new RM tests go red.** `crates/cobaltite-rules/rules/RM.toml:30` has `embedded-sign = "ebcdic"`, and `crates/cobaltite-java/src/lib.rs:407` refuses every such program: "not supported in Java: signs in digits other than those of SIGN"ASCII"". Tried with 296, an RM program with one unsigned COMP-3: `java --dialect RM` refuses it. In a project with `dialect = "rm"`, `run` prints NUMERIC and `java` exits 1. Both lines are also on the join.
   - PRT-041, `numeric_of_rm_with_another_level_uar027` (policy_of_file.rs): `f.java` asserts success and fails.
   - PRT-036 to 038, `each_main_tells_its_rule_of_the_unused_half_byte` (programs.rs): `translated_together(.., Dialect::Rm).unwrap()` panics on CLASSRM, so the MF, IBM and GC steps do not run either.
   - **Missed before:** NUM-610, 636 and 637 say `java right dialect RM`. `arithmetic_cases.rs:237` passes only `--dialect`, so all three go red. NUM-610 is refused too, but without `(UAR027 `.
   - To do in the design: say that RM reaches Java only with ASCII signs, and set the Java column of these rows by that. In programs.rs, translate CLASSRM under `with_rules`, with the RM rules and `embedded_sign = Ascii`, as `crates/cobaltite-java/tests/rm_cobol.rs:12-17` does. For PRT-041 and the NUM rows, either expect Java's refusal or give the case such a rules file (I did not try one with the command).
   - `docs/using/numbers.md:339` (and zh, ja) says of IBM, ISO and RM together that "Java stopped"; for RM, say that Java does not translate it with the settings of the dialect.
2. **No statement on check, lint and graph for the new rows** (ledger README, "Stages"). There is no "not looked at", but design/move-arithmetic.md and design/policy-at-run-time.md say nothing for them either. One tested sentence for each group is enough. Fact for it: for GC `IF N = FUNCTION MAX(U(ALL))`, `check` of 296 says nothing and exits 0, while the patched `run` refuses it before the start. Decide whether `check` tells it, then write and test that. I did not try lint and graph.

**Small, in the same round**
3. Sources "cobc 3.2, measured" (NUM-680 to 687) and "cobc 3.2" (PRT-035, 038) are not in the form of design/README.md, `measured: <file>`. For NUM-680 to 685, say in the row that cobc does not compile `T(ALL)`.
4. docs/translation/java.md (three languages) does not tell the limit of PRT-040, IBM by its `main` after MF in one JVM.

**Not to be corrected here** (for found.md; scores C M R G U)
- PRT-039, `run` alone after GnuCOBOL reads 2345 without a word: 6 0 1 0 4.
- PRT-040, UAR022 stays in the JVM; older than this task: 6 0 1 0 4.

**Checked and right**
- Expected results of NUM-680 to 687 against `counted`. The nested forms of 686 and the first comparison of 687 also ran in `run` and Java of 296, with the expected output.
- No id is taken twice.
- `Unspecified.java` still lacks UAR027; it is generated in loop 3.

I edited nothing in the repository, the worktrees or the patches, and removed my scratch copies.

## Cause of the returns (pm, 2026-12-29 23:14)

The rows were written from the source text; what the dialects can do at all in Java was not looked at, and no machine showed it. The binary of batch 296 is enough for that: each new program is tried with `run` and `java` of it before the row says yes. Decided: `check --for run` (and compile, java) tells the refusal of ALL; plain `check` stays silent. PRT-039 and 040 stay known defects (found.md).

## Review 5 (PASS)

T1133, 5th review (round 4), by reading, with trials on cobaltite.296. Both patches apply on refs/join297/3, design first. Nothing was compiled.

**(1) Design and rows: PASS. (2) code.patch: PASS.** I found nothing that has to change before loop 3.

**Product code:** the parts for `unused_half.rs` and `Cobol.java` are the same as in round 3, apart from index lines. The rest of code.patch is tests and the rule file.

**My points of round 4**
1. **RM/COBOL in Java: met.**
   - NUM-610, 636 and 637 now say Java `no`, with the words of its refusal. The words fit what `not_yet` compares.
   - NUM-688 to 690 with `--rules rm_ascii_signs.toml`: 296 runs them, and translates them to Java, which runs. 689 and 690 give the expected result both ways; `compile` takes the option (tried once). 688 stops at UAR027 only with the new code; 296 shows 12345 with `run` and stops in Java with the old message.
   - The project of PRT-041 with the rule file is run and translated by 296.
   - PRT-036 to 038 translate CLASSRM under `with_rules`.
   - `three_ways/selection.rs` leaves a dialect with `+` to its own test, so the new form breaks nothing there.
2. **Check, lint and graph: met.** The statement is in both design pages, with two tests in `check_for.rs`. With 296:
   - `check` and `lint` say nothing and exit 0 in gc, ibm, mf and rm, and for both programs with ALL.
   - `--for run,compile,java` tells only Java's refusal of RM.
   - The graphs are the same, as the tests expect.
   - That `--for` tells the refusal of ALL, once for each command and at line 9, I could only read (`conditions.rs:1296`); 296 does not have that refusal.
3. **Sources: met.** I compared all 627 cases with their rows by a script: title, ways, and the source of every measured or non-MF case. No difference, no id taken twice.
4. **java.md and numbers.md: met,** the same in en, zh and ja.

**For loop 3**
- `Unspecified.java` gets UAR027 there, in the same commit.
- Look first at `a_refused_comparison_with_all_gnucobol`, `numeric_of_rm_with_another_level_uar027`, `each_main_tells_its_rule_of_the_unused_half_byte` and NUM-680 to 690: these depend on code that no machine has run yet.
- PRT-039 and PRT-040 stay known defects for found.md (scores C M R G U: 6 0 1 0 4 each).

I edited nothing in the repository, the worktrees or the patches, and removed my scratch copy.

## Review 6 (RETURN)

Unit test review of unit297, 4a5cc9129. By reading, no cargo; NUM-629, 645, 648 and 649 measured again with cobc 3.2.
**T0922 RETURN (code). T0913 RETURN (code; design for its rows). T1133 RETURN (design: NUM-629; code: the rest). T1136 PASS. T1138 RETURN: no fault found, the Windows run is missing.**
Counts: 125 + 18 results, 3869 + 214 passed, 6 + 4 failed. Both commands together started every named binary. 1.91.1: exit 0.

**T1133**
1. NUM-629, design. cobc gives 027/002/007, so the row is right. All three ways stop at the 2nd INSPECT: `put_integer` (runtime statements.rs:660) and Java `Cobol.counted`. design/strings-dialects.md:30 and STF-360 have this for POINTER as a known defect; NUM-629 says `ok`. Settle one GC rule (keep the last digits, as measured) for TALLYING and POINTER, update STF-360, then code both sides.
2. NUM-645, 648, 649, code, Java only. `items_with_halves` (java/src/unused_half.rs) takes an ADD without a phrase only if `scale == 0`. Items with P get no characters, so `added_with_p` skips the check. Also put items with `scale < 0` into `checked`.
3. the_guide_on_numbers, test (arithmetic_cases.rs:753). `MOVE REC TO SHOWN(1:3)` goes to a PIC 9(5), which Java refuses (texts.rs:678/828). Make SHOWN PIC X(5) in `of_group`. The later GC `with_p` step should fail in Java until 2 is done.
4. every_point_is_asked_for, code. runtime number.rs:149-163 calls `decide(code, …)` with a variable; the scan needs the literal. Write `decide("UAR020", …)` and `decide("UAR027", …)` in the match; do not use NOT_YET_ASKED.
5. PHV-405, list. Java's tests/sql.rs includes cases.rs, so the function is not in that file. Drop the second test name; the `yes` for Java stays true.

**T0913**
6. PHV-407, list. Write `GUID-E8EED541 (Oracle Pro*COBOL Programmer's Guide 19)` and `GUID-50BE1BB8 (Oracle Database Globalization Support Guide 19)`.
7. groups_and_for, test (check_for.rs:857). `analyze` takes no `--sql` or `--dialect`. Write a cobaltite.toml with dialect and sql, as `graph_of` does (line 83), with only G.cbl as source.
8. a_table_of_tables, test (compile.rs:3018). The new refusal follows PHV-315 (7-16, PCB-00240). For `O` expect "is an item of the table R"; for `O(1)` and `O(1, 1)` the text of PHV-373 (7-3). Check R and T too: the loop stopped at the first. The remedy "write :R" is wrong here, as R is refused itself: code, small.
9. hostfor (with_the_database…, in_java…), code. FOR with single items: `first` comes from `s.text` and is "FOR" (to_database.rs:515-516; Java CobolSql.java:9883-9884). So `changes` is false and the row count is lost. Take `first` from the text without FOR, in both.
10. defects_with_the_database, design rows and files. PHV-019, 032, 039, 040, 043, 052, 060, 075, 111, 118, 129, 130, 131, 161 do what the page says: state `ok`, columns `yes`, programs to tests/oracle or oracle-refused. Three more are wrong fixtures:
   - phv042 and phv116 name `:C20-G2.X`, `:M03-G.GV`; the items are C20-X, M03-GV (also C20-Y, M03-GK).
   - phv074.out lacks the two trailing blanks of `c  zzza  `; with them it is right too.

**T0922**
11. three_ways, code (Java). READ or START of a file never opened, ASSIGN DYNAMIC W: run says `F (F)`, Java `F ()`. `named()` sets the name only at OPEN (java files.rs:881/888). The local main binary does the same, so it is older; the new program in uses.rs shows it. Give Java the item's name in the message; no line in messages.tsv.

**58 changed results:** all look meant, 15 are in no `Changed-results:` line (cause from the diff, not from old and new texts).
- T1133: policy_of_file numbers_uar020… #d2c66c63 (IBM, UAR027: 0 → 3); NUM-375, NUM-380 (UAR020 wording). Its commits have no such line at all.
- T0922: six of mf_run_time_directives `file_status_with_filetype_21`; FILES-951, 953, 955, 957, 959, 961 (UFI061 wording).

**Did not run**
- `refused_programs_share_no_object_with_the_others` (T0913): 0 tests, as oracle.rs needs `--features oracle`, and the Oracle step filters it out. My script found no shared object; run it properly and correct tests-for.py's command.
- T1138: FILES-1025, FLT-022 and CALLS-257 need a green Windows run; their Linux parts passed.
- Skipped: `a_read_only_file_system…` (needs COBALTITE_TEST_SUDO=1); no row names it. No JA16SJIS database in the Oracle suite.
No failure is an environment fault.

## Review 7 (RETURN)

T1133 code review of 2c9875486 + 451cc81da: **RETURN** (guide and rows only; I found no fault in the product code). Read only, no cargo; both points were visible earlier ("missed before").
1. **Confirmed, guide:** `docs/using/numbers.md`:343 and 456 (zh, ja :345 and 458) name only `ADD` and `SUBTRACT` for `9(4)P`. The step of `PERFORM VARYING` stops too (NUM-648; `compatibility/execution.md`:524 says so), and the remedy "use `COMPUTE`" does not fit a loop. Name the step and its remedy (correct the data, or an item without `P`) in all three languages, with a test.
2. **Confirmed, tests:** NUM-645 to 649 have no program with `SUBTRACT` or `ADD`/`SUBTRACT CORRESPONDING`, nor the guide's remedy `COMPUTE`, for an item with P. By reading, both `CORRESPONDING` forms reach the same refusal. Add rows. I measured cobc 3.2 with X"12345F" in `9(4)P COMP-3`, amount 10: COMPUTE + 10 02346, MULTIPLY and DIVIDE by 1 02345, `ADD 10 0` as two items 02346, SUBTRACT 02344, CORRESPONDING 02346 / 02344.
3. **Java against run, right by reading:** items with P now get their characters for ADD, SUBTRACT, CORRESPONDING and the step. COMPUTE, MULTIPLY, DIVIDE and a sum with an item set the half byte to zero in both, as cobc does. INSPECT TALLYING into such an item is outside this: the main binary refuses it before the run ("N is not an integer").
4. **Review points 2 to 5 met:** `decide("UAR020"…)` and `decide("UAR027"…)` are literals the scan finds; SHOWN is `PIC X(5)`; PHV-405 names one test. Point 1 is met as you decided: NUM-629 is `right` and NUM-691 `wrong` in run, compiled and Java, row state `defect`, both design pages say it, the fix is T1168.
5. **`Changed-results:`** covers the three T1133 programs of the test review, and the named function and case ids exist.
Next round: only points 1 and 2.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
