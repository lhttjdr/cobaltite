---
id: T1126
title: Root 4: subscripts and senders are found when the page says: each operation says once or late (held.rs of T1046)
short: 根源：下标求值时机不统一
state: merged
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t1126-evaluate-when
branch: t1126-evaluate-when
depends: [T1122, T1046]
claims: []
progress: 100
batch: 297
commits: [420d9d549, db5729cb4, 10a4f15c2, 3d50e85df, 2c8226e15, ccbe17a0d, b5e289f98, 7c05b004f, 3bee8f855, 42597097f, a743dbf69]
started: 2026-12-29
actual_min: 331
updated: 2026-12-30 05:28
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 4.

## Log
- 2026-12-30 04:11 runtime-engineer 2: gc-copy.patch on 2e7fc4890: GnuCOBOL sends a zoned item with a subscript to several receivers from a copy from the first operation on (`is_sent_from_copy`), WHN-282 to 285, measured with cobc 3.2 (zoned-copy*.cob beside the patch). This settles the open point of the line below. ZONED_MOVED_SOURCE is an internal error now, as no program reaches it. Tests: evaluate_when 10/10, gnucobol of interp 80 and Java 40; on 6e5849c96 also call_cases 6, string_subscripts 16, arithmetic_cases 16, results_of_run (no GC program of the list with another result).
- 2026-12-30 03:45 runtime-engineer 2: last.patch (words, rows WHN-279 to 281, no product code). GnuCOBOL, measured with cobc 3.2 (-std=default, ibm, mf; zoned-copy.cob beside the patch): a zoned sender with a subscript goes to several receivers from a copy, which alone is corrected, and an overlapping receiver gets the held characters. So the two programs of code review 3 are right on the join, and main is wrong. Open: without a LINKAGE receiver, and by the first operation, main and the join still correct the item or refuse the overlap, which cobc does not.
- 2026-12-30 03:40 runtime-engineer 2: code-review-1 and 2 and the design points answered. Third state: since-second-hand-in.patch; on the joined tree 9b143599b: wording.patch (docs, design) and one-by-one.patch (code, cases), tested there: evaluate_when 8/8, string_subscripts 16/16, design_cases, docs_contents, manual_pages.
- 2026-12-30 02:46 runtime-engineer 2: design-review-late-rows.md, points 1 to 4 done (page, table, guide, 291b/c with ISO:1985); rows9: all green. The difference to the first hand-in is since-first-hand-in.patch.
- 2026-12-30 02:42 runtime-engineer 2: code of part (a) finished and handed in, see Result.
- 2026-12-30 PM: WHN-180 stays (MF, BYTE-MODE-MOVE with several receivers: not yet).
- 2026-12-30 PM: K2 stands: a part longer than the copy stops at the copy. Cases 5, 6, 7 of it/B297.md are to be corrected to that.
- 2026-12-29 PM, cause of the returns: the first design described results, not what the coder has to write (signature, order in Java, what happens until T1118). Decision: the looks at held operands go behind the hidden variables in this task; `known` takes an enum for the operand.

- 2026-12-29 22:18 pm: step 1: design and case table, reviewed before the code.
- 2026-12-29 22:40 runtime-engineer: step 1 written, 420d9d549: design/evaluate-when.md, design/cases/evaluate-when.tsv (WHN-, 69 rows: 26 defect, 43 no-test). Tried with cobaltite.296 `run` in MF, IBM, GC, the main defects in ISO:1985 and RM too, Java for most, cobc 3.2 for GC. Compiled programs only read: here each ends with "the program cannot be started", or does not link (`cbl_move_to_ibm`), as the runtime library beside cobaltite.296 does not match it.
- 2026-12-29 22:46 runtime-engineer: review 1 read; slice 1 begun (code before the order of loops).
- 2026-12-29 23:05 runtime-engineer: stopped the code on the new order. Design and table corrected for points 1 to 11, db5729cb4 (107 rows: 41 defect, 61 no-test, 5 unsettled). precheck.py text main: exit 0; own format check of the table: 0 faults; cargo test design_cases not run. Code of slice 1 as it was, never compiled: ~/.cobaltite/patches/batch297/t1126/slice1-code.patch (on 420d9d549 or db5729cb4), also uncommitted in the worktree; programs of the rows: cases.txt there.
- 2026-12-29 23:22 runtime-engineer: design of part (a), 10a4f15c2: mechanism, MOVE, TRUNC"ACU", looks of Java (79 rows: 36 defect, 41 no-test, 2 unsettled). precheck.py text main: exit 0; own format check: 0 faults; cargo tests design_cases and manual_pages not run. No code changed. Saved for later in ~/.cobaltite/patches/batch297/t1126/part-b/: part-b.tsv (59 rows), initialize-for-T1137.tsv (8 rows), design-whole.md (the page with all statements), evidence.patch.
- 2026-12-29 23:28 runtime-engineer: review 3 answered, 3d50e85df: section 6 and what it needs in 3, 5, 9, 10; 5 new rows (84: 38 defect, 44 no-test, 2 unsettled). precheck.py text main: exit 0, own format check 0 faults; cargo tests not run. No code changed.
- 2026-12-29 23:35 runtime-engineer: role is now designer only; no code written today. All code saved as ~/.cobaltite/patches/batch297/t1126/code-begun.patch on 3d50e85df (14 files, applies cleanly, never compiled), worktree clean. What the code needs and the page did not say: 2c8226e15 (sections 3, 5, 8, 9, 10, 11, WHN-171 to 173). Not reviewed yet: it changes the passed page where `is_taken` was said to fall away.
- 2026-12-29 23:41 runtime-engineer: design-review-5.md answered, ccbe17a0d: 1 → section 11 (border), WHN-174; 2 → sections 3 and 6 (`Which`, no rules, GC reads again), WHN-175; 3 → section 9, WHN-176 to 178 and 180; 4 → section 3, WHN-179; small: WHN-172, 173, section 10. precheck.py text main: exit 0, own format check 0 faults, cargo tests not run.
- 2026-12-29 23:45 runtime-engineer: WHN-177 with unguaranteed sends the held bytes, b5e289f98 (table, sections 9 and 11). No other row differs: CALLS-580 to 585 and 700 are one operation each.
- 2026-12-30 00:01 runtime-engineer (designer): K2 and K10 of it/B297.md in the design, 7c05b004f: WHN-181 to 185 (size of a copy), WHN-168 with the words of MUF-279. The code needs the stop when the copy is taken; tests of 181 to 185 only on the tree with T1017. With this, cases 5, 6 and 7 of it/B297.md expect the stop.
- 2026-12-30 00:06 runtime-engineer (designer): t1126-design-review-k2.md answered, 3bee8f855: 1 → section 9, WHN-186, 187; 2 → WHN-188. The ways out tried with run of 296 on items long enough.
- 2026-12-30 00:14 runtime-engineer (designer): 42597097f. CORRESPONDING finds its subscripts once in MOVE, ADD, SUBTRACT (WHN-020 to 027, 189 to 194; IBM p. 787, FCD 2001 p. 824 read); IBM fills with a copy too (WHN-195 to 197, WHN-100 is MF only); WHN-187 corrected. ADD and SUBTRACT CORRESPONDING so come from part (b) into part (a).

## Time
- 2026-12-29 22:15 → 2026-12-29 22:40 runtime-engineer, 25 min (step 1)
- 2026-12-29 22:46 → 2026-12-29 23:05 runtime-engineer, 19 min (slice 1 begun, design corrected)
- 2026-12-29 23:08 → 2026-12-29 23:22 runtime-engineer, 14 min (design part (a))
- 2026-12-29 23:26 → 2026-12-29 23:28 runtime-engineer, 2 min (section 6)
- 2026-12-29 23:29 → 2026-12-29 23:35 runtime-engineer, 6 min (code read, design completed)
- 2026-12-29 23:38 → 2026-12-29 23:41 runtime-engineer, 3 min (design, review 5)
- 2026-12-29 23:42 → 2026-12-29 23:45 runtime-engineer, 3 min (design, WHN-177; start estimated)
- 2026-12-29 23:49 → 2026-12-30 00:33 runtime-engineer, 44 min (code of part (a), loop 2; session ended, end taken from the file times)
- 2026-12-30 00:43 → 2026-12-30 02:42 runtime-engineer 2, 119 min (code of part (a), taken over)
- 2026-12-30 02:44 → 2026-12-30 02:46 runtime-engineer 2, 2 min (review of the late rows)
- 2026-12-30 02:47 → 2026-12-30 03:40 runtime-engineer 2, 54 min (code reviews 1 and 2, no refusal for 291)
- 2026-12-30 03:42 → 2026-12-30 03:45 runtime-engineer 2, 4 min (design review, code review 3, measurement)
- 2026-12-30 03:47 → 2026-12-30 04:11 runtime-engineer 2, 24 min (code review 4, the copy of GnuCOBOL)
- 2026-12-29 23:59 → 2026-12-30 00:01 runtime-engineer (designer), 2 min (K2, K10)
- 2026-12-30 00:05 → 2026-12-30 00:06 runtime-engineer (designer), 2 min (K2, ways out)
- 2026-12-30 00:08 → 2026-12-30 00:14 runtime-engineer (designer), 6 min (CORRESPONDING, fill)
- 2026-12-30 00:19 → 2026-12-30 00:19 runtime-engineer (designer), 2 min (sources, WHN-198)

## Result

Step 1 (commit 420d9d549). The cause: one statement becomes several operations, and each finds the operand again.

Wrong now:
- All dialects: MOVE of an item with a subscript to receivers of several kinds (WHN-001 to 006); refused though valid: sender and subscript in one record (WHN-010).
- MF: TRUNC"ACU" stores COMP-5 receivers last (WHN-007, 008).
- MF, IBM, ISO 1985, RM: SET TO, UP BY, DOWN BY with several receivers (WHN-050 to 053); ADD and SUBTRACT CORRESPONDING (WHN-023 to 025); SEARCH VARYING (WHN-073); INITIALIZE ... BY item (WHN-060).
- GC: ADD, SUBTRACT, MULTIPLY, DIVIDE with one item sent (WHN-030 to 036); INITIALIZE ... BY literal (WHN-061).

Slices, each under 2 h (rough: about 1 h each, most of it pool tests):
1. `when.rs` with both matches; MOVE; TRUNC"ACU" and RETURN-CODE in the order of the statement.
2. SET TO, UP BY, DOWN BY, objects; rule `run.sender-subscripts` with the value of GC.
3. ADD and SUBTRACT CORRESPONDING, SEARCH VARYING, INITIALIZE.
4. GC: arithmetic with one item sent.
5. STRING, UNSTRING, INSPECT, RETURNING asked at the same place, results as now; screens, XML, JSON, DL/I, ALLOCATE looked at; one generated program for each statement in `three_ways/generated.rs`.
Slices 1 to 4 change results: guide (en, zh, ja), compatibility tables, evidence and `Changed-results:` lines go with each.

For the reviewer, as no page says it outright:
- INITIALIZE: identifier-1 once at its turn, the item after BY for each implicit MOVE.
- ADD and SUBTRACT CORRESPONDING and SEARCH VARYING for MF: once by the general rule of ANSI IV-18, as for RETURNING.

Points of review 1, where they are answered in design/evaluate-when.md: 1 → 3 "What is held", rows 018, 019, 091; 2 → 3 and 5 step 6, rows 124, 125; 3 → 6, 8, rows 060, 062, 064, 065, 122; 4 → 4, docs/evidence/README.md#subscripts-by-the-general-rule; 5 → 3, rows 092 to 098; 6 → 4, rows 107, 108; 7 → 4, rows 109 to 121; 8 → 6, rows 090, 091; 9 → 9; 10 → 1, 7; 11 → 5, row 123.

What the saved code does not yet follow in the design: a statement without an answer is passed over and not an internal error; the check compares when an operation is added, not at the end of the statement. Not written yet: guide (en, zh, ja), compatibility tables, test file of NUM-529 and NUM-580.

### Part (a), 10a4f15c2: review 2, where it is answered (design/evaluate-when.md)

- 1, 2 (INITIALIZE): taken out, for T1137. 3: section 3 "What is held", section 5 step 6, rows 138 to 142 (139 is a defect of today): also functions with decimals are held, so no valid program meets the internal error; STRING, UNSTRING, INSPECT lose their refusal for them. 4: sections 3 and 4, rows 130 to 133, 145, 146. 5: gone; the other statements answer `Unasked`, row 167. 6: section 7, rows 163 to 166.
- 091: X is PIC 9; with PIC X it is row 126. 114: same storage twice is rows 135 to 137, and 135 is a defect of all dialects (G = 5, right is 3).
- 100: only a receiver which starts behind the first byte of the sender, in MF and IBM. My first row (R starts where A does) was wrong to refuse: rows 127, 128. ISO 1985 and GC run both (143). IBM `MOVE S TO S N S(2:3)` runs today and stays (144): receivers of characters are not split for it.
- 101: no refusal, the function is computed once.
- Looks of Java (T1118): section 6, `known`, rows 150 to 162. Seen today: Java stops too early (150, 151, 153), goes on where run stops (152), and shows another result (155, 158); run is wrong too in 155, 156, 158. Rows 150 to 162 and 126 to 146 were tried with cobaltite.296 where they say today's result; compiled programs only read.

The saved code does not follow this design yet: function results and arguments, row 100, `known`, `None` as an internal error, the check at the end of the statement.

### Review 3, where it is answered (3d50e85df)

- 1: section 6, table of the two questions; CALLS-1100, 1106, 1110 to 1112 are named. They are on refs/join297/3, not yet in this branch. 2: `Evaluated` in 3 and 6, section 5 steps 2 and 6, section 10, WHN-168. 3: "No look comes before ..." in 6, WHN-169; the same holds between receivers, WHN-170, where Java 296 names SN and run SE.
- Small: WHN-147 (MOD), 148 and section 5 step 6 (an implied MOVE has one receiver).

### Code of part (a), handed in (batch297/t1126/code.patch and design-rows.patch, both on a743dbf69)

- Code and table belong together: `the_table_has_the_cases` and `design_cases` need design-rows.patch. Nothing is committed; precheck.sh, golden full and NIST were not run.
- Waiting: WHN-168 (T0966), WHN-181 to 188 (T1017, `can_leave_item`). The guide already tells the stop of 181 to 188.
- Java `defect` until the looks go to their turn (T1118): WHN-150 to 153, 170, 175, 270 to 274, 276, 278. Java's operations read the original item, so `known` with `Look::Bytes` can answer `Turn` for a kept sender.
- Not in the passed design: rows WHN-290 to 293, and the Java refusal of 291 (one function in the subscripts of two operands found at different times). `located_functions` missed the receivers of MOVE, so Java evaluated the function again for each pair; `late_functions` finds those evaluated again.
- WHN-291: run is right (HRLHLHPDFA02, WHN-022, 138): 27273040. WHN-275, 277 with RM: only the data of the case was wrong (COMP is no binary there).
- Columns corrected in the table: 017 compiled and Java no; 096, 129 Java no; 151, 156, 157 compiled no; 162 with item W; 006 Java defect. NUM-529, 580: Java yes.
- For the reviewer: WHN-275 with the group as a parameter: `Turn` for Y, `Filled` with both in WORKING-STORAGE. WHN-123: a LINKAGE receiver before another kind costs a copy, as `can_share` takes it for possibly the sender.
- Older defect found: Java does not read a national item as a number in any MOVE ("' 3' is not a number"); run does (WHN-006).
- Changed-results: IBM, crates/cobaltite-interp/tests/gnucobol.rs::corresponding: Enterprise COBOL 6.4 Language Reference p. 787, docs/using/move-subscripts.md

### Third state (after code-review-1 and 2)

- These replace what is said above on 291 and 180: Java evaluates the function again at the turn of the receiver (`NumberCall::copies`), so nothing is refused; WHN-180 runs, and WHN-298 is the stop where P really was changed.
- A receiver which only might share changes neither result nor stop: the bytes of the sender are compared with the copy at the turn. WHN-299: the stop of CALLS-577 stays. Found in the same round: IBM with URR061=unguaranteed, WHN-177 and 197, now "11111 " as before this task; the passed design had "11234 ".
- Still hidden by a copy, by reading only, not run: GnuCOBOL, run.zoned-moves, a zoned sender with a subscript or part and a LINKAGE receiver (design/evaluate-when.md, section 10).
- WHN-294 in Java: the refusal of the CALL does not know the program of the parameter in `shared_storage`, so the row has the words both forms share.

## Notes for others

- T0966, GC: cobc 3.2 gives T(1) for `MOVE F(I) TO T(I)` where F changes I from 1 to 2 (Micro Focus: T(2), MUF-132).

- GC: `MOVE FUNCTION LENGTH(S(1:I)) TO I J`, I = 2: cobc gives 55, `run` 22. GC: `SET IA IB TO IA + 1` runs, cobc refuses it. Neither is in the table.

## Review 1 (PASS)

T1126 design, 420d9d549: **GO WITH CHANGES** (points 1-5 before the code, the rest with it). I tried `run` (296) and cobc 3.2. I did not try Java, compiled programs, or WHN-006, 009, 017, 024, 025.

**Defect rows.** WHN-001, 003, 004, 005, 010 are confirmed: the pages say it (HRLHLHPDFA02, IBM p. 401, VI-103) and today's output is wrong or refused in MF, IBM and GC (001-005 in ISO 1985 too). 007 and 008 are confirmed for MF. 023, 050-052 and 073 are wrong today in MF, IBM and ISO 1985. 030-036 are confirmed with cobc `default`, `ibm` and `mf`. 031 also holds for COMP, COMP-5, COMP-3, ROUNDED and SIZE ERROR; add those as rows. 005 is 3333 in cobc too: add GC.

1. **A held sender loses URR061.** `add()` runs `check_shared` on the operation it gets, and a hidden item shares nothing. `MOVE C(I) TO I G D(I)`, D redefining C, C(2) = 2, must still stop at D(I) (docs/using/overlapping-operands.md). Step 5 covers only held subscripts. Keep the original place for `Shares`; add rows for MF and IBM.
2. **"Does not compile without an answer" holds for a new `Operation` only.** `Lowerer::add(operation, node)` takes no `Statement`, and there are about 130 `self.add(` calls, so a new or forgotten statement compiles. Make `add` require the statement and role, or check the finished list: no later `Once` operand depends on an earlier change. Also, as I know the clippy lint (not run), it does not look at a match on a tuple `(statement, role)`: nest the matches.
3. **INITIALIZE, WHN-060 and 064, is `unsettled`, not `defect` / a fixed result.** HRLHLHPDF90B, IBM p. 352 and VI-93 say only "as though a series of implicit MOVE". Read as for MOVE CORRESPONDING, GE(I) is found for each item (223256); by IV-18 it is once (223456). The design takes "once" for identifier-1 and "each" for BY from the same sentence. No page, older manual or example I found decides it. Register a point, only where the subscript really is in what is changed. 062 and 065 rest on the same reading. WHN-063 (each identifier-1 at its turn) is sound: the order rule, and ISO CD 2009 / FCD 2010, 14.9.19 rule 3, "as if a separate INITIALIZE" (support only).
4. **ADD/SUBTRACT CORRESPONDING and SEARCH VARYING once: sound, no point needed.** IBM p. 67 and IV-18 have the general rule, and pp. 295 and 437, VI-124/125, HRLHLHPDF802, FC08 and FC01 make no exception. For MF it is ANSI only, as decided for RETURNING. Record that search in docs/evidence/README.md; it is there only for RETURNING.
5. **How a value is held is not said.** `item_held` makes a binary number, which loses invalid digits, signs and half bytes that a group receiver must get. Hold the bytes with kind, size and ODO length. Rows: sender signed DISPLAY, COMP-3, edited, non-numeric contents, large group, undefined item.
6. **`Write`, `Rewrite`, `Release` are not `Single`.** FROM is a MOVE, then the statement (HRLHLHPDFC0E, ANSI WRITE rule 3). `WRITE R FROM W AFTER ADVANCING N LINES`, N in R: `run` gives the 3 lines of the new N, which is right. A general "once" would break it. Row needed.
7. **Other missing rows:**
   - READ INTO T(K), K the RELATIVE KEY or the DEPENDING item of the record
   - CALL BY CONTENT / BY VALUE T(I); INVOKE arguments and RETURNING (in the design, no row)
   - MOVE, ADD and SET with a LINKAGE or based sender or receiver
   - "does not apply" with a reason: SORT/MERGE, START, READ KEY, GENERATE (SOURCE, SUM), EVALUATE
   - EXEC SQL: "no case can arise" is shown for Pro*COBOL only (7.3.1.1); Db2 and OpenESQL need a page or "not looked at"
8. **WHN-010:** when the refusal goes, a sender which overlaps a receiver must still meet URR061 for MF and IBM. For ISO 1985, VI-69 calls it undefined, and `MOVE X TO I G C(I)` with X on C(1) runs there today. Row for each.
9. **Changed programs:** no valid program should stop, except by point 3. Results change silently for SET, ADD/SUBTRACT CORRESPONDING, SEARCH VARYING, MOVE (all) and GC arithmetic. The design names no guide page: add old and new with a tested example (en, zh, ja) and `Changed-results` lines.
10. **One place for the three ways:** true for what the lowerer holds. Until section 7 is done, Java `sent.rs` (`is_taken`) and RETURNING in all three still decide. `done()` only claims what the executors do: each arm with several places needs a three-ways test; many rows are only `read`.
11. **Speed:** a MOVE with one receiver and one operation gets nothing added, only a check when lowered. Cost comes with several receivers: step 4 splits grouped ones, and `can_share` holds for every LINKAGE item. Split and hold only on a dependency.

## Review 2 (RETURN)

T1126 design, db5729cb4: **RETURN**. I read the commit and ran small programs with `run` (296) and cobc 3.2. I did not try compiled programs or Java. The uncommitted code was not read.

Points 1, 2, 4, 6, 8, 9, 10 and 11 of review 1 are answered. Points 3, 5 and 7 are only partly answered (1, 2, 4 and 5 below).

**Must change**
1. **INITIALIZE would refuse ordinary LINKAGE programs (WHN-060, 062, 064, 065, 122).**
   - Section 6 refuses where the subscript "is in what the statement changes". Section 5 counts LINKAGE items as dependent where one *could* be at the other's address. So `INITIALIZE GE(I)`, with the table and I as two parameters, is refused by default. It runs today in all four dialects.
   - The refusal must ask what is certain (`shares`, as for STRING), not `can_share`. Say what happens when both really are one storage. Add rows: table and subscript both LINKAGE, and only one of them.
2. **The INITIALIZE point has no full search.** The new evidence section names three manuals, ISO drafts and cobc, but no vendor examples, other versions or web search. `evidence-search` allows no registered point without the web search. The point also needs its code, message and `--unspecified` example. The reading itself (unsettled, late with `unguaranteed`) is right, and so is WHN-063.
3. **Step 6 (internal error) hits valid programs.** `hold_value` leaves a function with decimals and a text argument as it is, where the items only *might* be the same. The check of the list then finds a `Once` operand which depends on a change. Example: `MOVE LC(FUNCTION NUMVAL(Q)) TO M G`, with LC, Q and M in LINKAGE. It runs today and gives 33 in MF, IBM, ISO 1985 and GC. Either hold the function's value or let the check use the same certainty as the hold. Row needed, also for STRING. Say the same for `Others` (screen, XML, DLI), whose answers nobody has looked at.
4. **GC reads a plain sender again (section 4), but no row has it.** `MOVE S TO S(2:3) G5`, S = "13542", I on byte 1 not involved:
   - GC: G5 = 11352, also in cobc
   - ISO 1985 and IBM: G5 = 13542
   - MF: refused today (BYTE-MODE-MOVE)

   One row for each. Without them, holding the bytes for all dialects would break GC unseen.
5. **`not looked at` is still in 10 rows:** WHN-059, 083 to 088, 113, 118, 120. Sections 4 and 10 say it too. Each needs an answer or a reasoned "does not apply".
6. **Check, lint and graph are not mentioned** in the design or any row. Needed: one tested statement for the group (do hidden items show in `analyze` or data flow, does lint report them?), and rows of their own for what `check --for run,compile,java` says of URR061, the INITIALIZE point and WHN-100/101.

**The rows you asked about**
- **WHN-091: the pages support the stop.** HRLHLHDPF60RU031 calls it undefined for two data descriptions, and IBM p. 326 "unpredictable". It is also consistent: without G the same MOVE stops today in MF and IBM. But the row must say X is PIC 9. With PIC X it already stops today, so "the MOVE runs" is false there. The guide must name this program.
- **WHN-114: right.** Today `run` gives 335, cobc 333. Add a row where the two parameters are the same storage (`CALL ... USING T T`): WHN-099 has only two different items.
- **WHN-100:** section 8 says MF and IBM, the row only MF. Add IBM, or correct the section.

**T1118: yes, they must share a mechanism.** Java writes its looks (`given_before`, `reach_before`, `undefined_before`, `unknown_before`) before the whole statement, from all its operations.
- A held subscript is a hidden item which the statement's first operation fills, so such a look would read it empty.
- For a `Late` operand the look reads the old subscript (`MOVE 4 TO I T(I)`, I = 0).

`when.rs` should be the one answer to "is this place known before the statement?". Looks at held operands go after the hidden items are filled, looks at `Late` ones to their turn. Write this in both designs, with a row for each case, and decide which task builds it first.

## Cause of the returns (pm, 2026-12-29 23:08)

Too much for one design: every statement, four dialects, 107 rows. Decided:
- INITIALIZE leaves this task: T1137, with its own search. Here its rows go; what runs today stays as it is.
- The design is passed in two parts: (a) the mechanism, MOVE and TRUNC"ACU" (slice 1), then (b) the other statements. Only (a) comes back now.
- `when.rs` is the one answer to "is this place known before the statement?", also for the looks of Java (T1118). T1126 builds it first; T1118 comes after it.

## Review 3 (RETURN)

T1126 part (a), 10a4f15c2: **RETURN**, for section 6 only (points 1 to 3). MOVE, what is held, refusals and section 7 pass. I read the commit and ran small programs with `run` (296), cobc 3.2 and one Java program; compiled programs were not tried.

**Must change: `known` is not enough for T1118 and T0966**
1. **It cannot say "only if control comes to the operand".** The section says the five looks ask `known` and "none of them decides that itself". T1118 needs more:
   - `STRING "abcdef" TE(K) INTO A` (A of 3 characters, K = 0): nothing changes TE(K), so the table says `Before`, and Java stops. `run` goes on after the overflow (tried: `abc`). T1118 has this as CALLS-1106, also for AND/OR and UNSTRING; CALLS-1100 and 1110 have it for a divisor of 0.
   - `ADD 1 TO I C(I)`, I = 0: `Unasked` gives `Before`. `run` goes on (tried); Java from 296 stops. CALLS-1111 wants it to go on, so "as now" would undo T1118.

   Say that `known` gives the earliest moment, and that whether control gets there stays with [calls.md] of T1118, which may only make a look later. Or add an answer such as "where the operand is evaluated". For `Unasked`, either compute the turn from the finished operations (that is when `run` looks), or leave those statements to T1118's rule. Name the CALLS rows which must stay true.
2. **A user function changes items without being an operation or a receiver.** In `MOVE F(I) TO T(I)`, F changes I. The table looks only at what "an earlier operation or receiver" changes, so T(I) is `Before` and is looked at with the old I.
   - T0966 needs it after the function: MUF-132 expects T(2), with HRLHLHPDFA02 as its page. So "not settled here: MUF-132" in section 10 is not right for a sent function.
   - The same gap is in steps 2 and 6: `operands(operation)` needs what an evaluated function can change (its BY REFERENCE arguments, EXTERNAL and shared items; unknown = everything).
   - Say how `known` names the moment "after the sender is evaluated, before the first receiver". `Filled` is defined by hidden items only. One row is enough here; the rest can be T0966's.
3. **Order between `Before` and `Filled`.** `MOVE SE(I) TO I G SN(5)`, both SE(I) and SN(5) beyond the bytes given: `run` stops for SE(I), the sender, first. By the table SE(I) is `Filled` and SN(5) `Before`, so Java names SN. CALLS-1112 has this order for a sender that is not held. Rule needed: a receiver's look never comes before the sender's. One row.

**Your questions**
- **My points 3 to 7:** answered for part (a). Point 3: WHN-138 to 142, functions are held. Point 4: WHN-130 to 132, 145, 146; the results agree with `run` and, for GC, cobc. Point 5: no `not looked at` left. Point 6: section 7. INITIALIZE is out.
- **WHN-091 and 126:** right, PIC 9 and PIC X are told apart. **WHN-100:** right for MF and IBM. For ISO 1985 and GC, WHN-143 is right: cobc gives `11234 `. **WHN-114 and 135:** right. For 135, cobc gives G = 3 and `run` 5. **WHN-101:** computing the function once is what HRLHLHPDFA02 says.
- **WHN-127 and 128:** consistent with the single MOVE today (IBM, ISO 1985 and GC run it, MF stops with URR061).
- **Section 7:** right. `cobaltite-graph`, `-semantics` and `-lint` do not depend on `cobaltite-ir`, so hidden items cannot show there. WHN-163 to 166 test it.
- **Section 9:** I found no further program that runs today and would stop. `MOVE C(I) TO I G D(2)` looked like one, but it already stops with URR061. The changed results are named by class, which is enough.
- **`Unasked` and a MOVE inside another statement:** no wrong result comes from it. By reading, every implied MOVE (READ/RETURN INTO, FROM, SOURCE of a report, arguments of a section, INITIALIZE) calls `move_to` with one receiver, so no later operation finds the sender again. A written MOVE inside ON SIZE ERROR or AT END gets its own note. The refusal that falls away needs several operations, so these callers never met it. Put this in the design in one sentence, with a unit test or a check that an implied MOVE has one receiver, as nothing guards it.

**Small, same round**
- Add a row for an integer function in a subscript without LINKAGE: `MOVE C(FUNCTION MOD(I 3)) TO I G`, T = "13542", I = 2. cobc gives 33; `run` stops today with "a subscript of C is 0" in all four dialects. It belongs in "runs now" of section 9.

## Decision on section 6 (pm, 2026-12-29 23:25)

`known` gives the EARLIEST moment an operand's place is known (Before, Filled, Turn, and after the sender is evaluated). Whether control comes there at all stays with the rule of T1118 in design/calls.md, which may only make a look later, never earlier. Statements that answer `Unasked` keep T1118's rule. The rows CALLS-1100, 1106, 1110 to 1112 stay true. A user function counts as something that changes what it can reach (unknown = everything). Everything else of part (a) passed: do not touch it.

## Review 4 (PASS)

T1126 part (a), 3d50e85df: **PASS**. I read 10a4f15c2..3d50e85df and tried WHN-169 and 170 with `run` (296, MF and IBM) and Java (296, IBM). Compiled programs were not tried.

**The three points are answered**
1. **Control:** `known` gives the earliest moment, and the rule of calls.md can only make a look later. `Unasked` leaves the time to that rule. CALLS-1100, 1106 and 1110 to 1112 are named as staying true, so T1118 is not undone.
2. **User functions:** `Evaluated` lies between `Filled` and `Turn`. What a function can reach counts as changed in steps 2 and 6, and unknown means everything. WHN-168 agrees with MUF-132 and HRLHLHPDFA02. A sent function is still computed once (section 8), so several operations do not call it twice.
3. **Order:** no look comes before that of an operand `run` uses earlier, and of several table lines the latest moment counts.
   - WHN-169: `run` and Java both name SE today, as the row says.
   - WHN-170: `run` says "a subscript of SE is 7" and Java names SN, so the defect is as told.

**WHN-147** is right: tried in the last round, `run` stops and cobc gives 33. **WHN-148** guards the implied MOVE as I asked.

**The rest was not touched.** The diff changes section 6 and what follows from it: the comments and `Evaluated` in section 3, steps 2 and 6 of section 5, the lists of section 9, and the MUF-132 line of section 10. In the table five rows were added and none changed. MOVE, what is held, the refusals and section 7 are as passed.

**For the next designs (nothing to change here)**
- **T1118:** its calls.md (branch t1133-java-usings) says the looks at unknown or undefined bytes "stay before the statement". Section 6 gives them `Filled`, `Evaluated` or `Turn` (WHN-151, 155, 156, 158). T1118 has to change that sentence.
- **Merge order:** section 6 points to CALLS-1100 to 1112 and to the control rule of calls.md. Neither is on this branch, only on t1133-java-usings. Join both in one batch, or the page points to rows which are not there.
- **T0966:** a function in the subscript of a receiver, and what it changes for later receivers, has no rows yet (section 10 says so). Those rows belong to T0966.

## Review 5 (RETURN)

T1126 part (a), 2c8226e15: **RETURN**, for points 1 to 4. I read only the diff from 3d50e85df and ran small programs with `run` and Java (296) and cobc 3.2; compiled programs were not tried.

**Must change (the coder would have to guess)**
1. **Java between this task and T1118.** Section 11 leaves the looks to calls.md and defers rows 150 to 153, 155, 156, 158, 162 and 170. But rows 154, 157, 159 and 169 need `Filled` too, as MOVE now holds the subscript.
   - Today's looks stand before the hidden variables. Java already refuses such a case for UNSTRING: `UNSTRING W DELIMITED BY "," INTO I SE(I)` in a first program with USING gives "not supported in Java: a subscript".
   - So `MOVE SE(J) TO M G`, with SE, J and M parameters of the first program, would be refused as well. It translates today and is right where the parameters differ.
   - Say what Java does until T1118: put the looks at held operands behind the hidden variables in this task (I would do this), or join both tasks. Add the row above.
2. **`known` has no `rules`.** Its table asks whether a sender has the answer `Late`, which `wanted` tells only with the rules (a plain sender of GC). Either add `rules`, or write that it is read from the finished operations and how. For a sender of GC which one operation reads again for each receiver, `receiver: None` cannot say which turn is meant. State the answer.
3. **WHN-100's refusal and LINKAGE.** "Asked of the addresses", and "no literal counts as one which can", leave open whether *might be the same storage* is enough.
   - `MOVE P TO M G`, all three in LINKAGE, runs today in MF and IBM (tried: 1234 1234). It must not be refused.
   - Write "only where both are certainly in one storage", and what happens if a CALL gives such an overlap. Add a row with G in LINKAGE; WHN-099 has only L and M there.
4. **Result of a function, "kind and longest size", then bytes: wrong for JUSTIFIED.** UPPER-CASE("abcd") into X(3) and X(5), both JUSTIFIED, gives `BCD` and ` ABCD` today. Held once in 5 characters and moved on as bytes, the first gets ` AB`. Use one hidden item for each kind *and size*, at least for JUSTIFIED. Add a row with several operations.

**Small, same round**
- WHN-173: the words of the Java refusal are missing; the row, its test and the guide need them.
- WHN-172: GC is wrong today too (`run` 5, cobc 3). Add GC to the row.

**The question from T0966: no role for arguments is needed now.**
- No operation calls a user function yet, so step 6 cannot report that gap. T0966 plans hidden results and `End::Activate`. A hidden result is no operand of the statement, so the MOVE itself stays clean.
- The design leaves room. `Role` and `operands` are matched without `_`, so a new `Role::Argument` and a field in `Uses` make every place answer.
- The answer will not be `Once`: arguments are found from left to right, and X BY REFERENCE is one storage (MUF-228 expects 12, MUF-226 the first T(1)). Put one sentence in section 10: "an argument of a user function is not `Sent`; it gets a role of its own with user functions".
- Cheap now, dear later: `receiver: Option<usize>` makes `None` mean "sent". An enum (`Sent`, `Receiver(usize)`) lets T0966 add `Argument` without a new signature for the looks of T1118. I recommend it, but it is no condition.
- T0966 also needs `operands` for a block end and the check across blocks. Both can be added later.

**In order**
- **Signature of `known`, the rest:** `statement`, and the operations without `Shares`, fit what Java's `operations(node)` gives.
- **Final check:** clear. It compares each operation with those before it and leaves hidden items out. For STRING, UNSTRING and INSPECT it compares only places, and RM/COBOL is left out, with reasons.
- **`is_taken` stays:** right. It is how Java reads the sender once within one operation, and `held.rs` only covers several.
- **WHN-171:** T = 13242 and G = 2 follow from C(5) = 2; refused today, as told. **WHN-172:** 3 is right. **WHN-173:** `000000 400` is right, and IBM, ISO 1985, GC and cobc give it today.
- **Section 11:** complete but for point 1.

## Review 6 (RETURN)

T1126 part (a), ccbe17a0d: **RETURN**, for one point only: one row and two sentences. Everything else is settled, so the next round is those lines alone. I read the diff from 2c8226e15 and ran small programs with `run` (296) and cobc 3.2. Java and compiled programs were not tried this time, so WHN-174 and 175 are judged by reading.

**Must change**
1. **IBM with `URR061=unguaranteed` changes its result, and nobody is told.** This is the program of WHN-177, `MOVE P TO M G` with G on the second byte of P:
   - Today the record is `11111 `, with the warning. By section 9 the receiver "gets the held bytes", so it becomes `11234 `.
   - docs/using/overlapping-operands.md says of this level: "The statement then does its steps one after the other, each with what is in the storage at that time". The design says the opposite here, so the coder has to guess which holds.
   - Sending held bytes is a fair choice: no page guarantees either result. Then add `unguaranteed: a warning, "11234 "` to WHN-177, name it in section 9 under "Another result", and say that the guide page gets the exception (en, zh, ja).

**WHN-180: accept it as "not yet".** I see no simple way to keep the result.
- Reading the place itself while nothing has changed it can only be decided in the run, as only the CALL tells whether M is P. The copy and the original would have to be compared, and one of them chosen. That means either a decision in each of `run`, compiled programs and Java, which section 8 rules out, or a branch inside a MOVE, which its list of operations does not have.
- Little is lost. P and G are two data descriptions, so HRLHLHDPF60RU031 calls the result undefined. HRCDRHCDIR8G only says that the characters go one by one.
- It is narrow: BYTE-MODE-MOVE, several operations, a sender which might be changed, and a real overlap through a CALL or an address. The stop comes in the run, before G is changed, and only in that program. Without the directive it already stops today.
- Tried: `11111 ` with the directive and a stop without it, as the row says. The guide names it, which is needed.

**The earlier points are answered**
- **Border with T1118:** the table in section 11 is clear. All five looks at held operands go behind the hidden variables in this task, and those at a turn wait for calls.md. WHN-154, 157, 159 and 169 are covered, and WHN-174 guards what translates today.
- **`known`:** it needs no rules, as an operand that was changed and not held must be `Late`. `Which` leaves room for arguments, and `Which::Receiver(n)` with the sender's place answers the second reading of GC.
- **LINKAGE:** only certain overlaps are refused before the run. WHN-176 is right. WHN-177 (default level) and 178 give today what the rows say; cobc agrees with 178.
- **Results of functions:** one hidden item for each receiver, of its own size. WHN-179 follows from it, and today's wrong result is as told.
- **WHN-172, WHN-173 and the sentence on arguments in section 10:** done.

Apart from point 1, I found nothing the coder would have to guess.

## Review 7 (PASS)

T1126 part (a), b5e289f98: **PASS**. I read only `git diff ccbe17a0d b5e289f98`; nothing was run for this round.

- **WHN-177** now has both levels. The default stops with URR061 as today. `unguaranteed` gives a warning and `11234 `, with today's `11111 ` named; I saw that `11111 ` with `run` (296) last round.
- **Section 9** lists it under "Another result", for IBM.
- **Section 11** names both pages which say "in order": `docs/using/overlapping-operands.md` and the URR061 line in `docs/unspecified-behaviour.md`, each in en, zh and ja. The exception is worded narrowly enough: a MOVE to receivers of several kinds, one of which can change the sender.
- **Nothing else changed**: one row, one line in section 9 and one new line in section 11.

With the earlier rounds, part (a) of the design is complete, and I know of nothing the coder would have to guess. WHN-180 stays accepted as "not yet".

For the batch, as said before: section 6 points to CALLS-1100 to 1112 and to the rule in calls.md, which are on branch t1133-java-usings. Join both in one batch.

## Review 8 (RETURN)

T1126 part (a), code: **RETURN** (points 1 to 3; 4 and 5 in the same round). I read the diff and ran only the old binary 296 (`run`, `ir`, Java); the new code was not run. Points 1 and 3 also go back to the design.
1. **MF with BYTE-MODE-MOVE: a program that is right today stops, with no real overlap through a CALL.** `MOVE P TO M1 G`: P PIC 9(4) = 1234 in WORKING-STORAGE, G a group redefining it from byte 2, M1 PIC 9(4) an unrelated LINKAGE item. 296 gives `1111zz`. New: `can_share(P, M1)` (`cobaltite-ir/src/held.rs:27`) copies P, and `Allows::Copy` (`shared.rs:83`, `refused_copy`) stops at G. Design section 9 and the guide limit WHN-180 to a CALL or address that puts G within P; there is no row for this shape. Same for P in LINKAGE and M1 in WORKING-STORAGE.
2. **The size check of a copy looks at the whole item, so a valid short parameter stops.** `cobaltite-interp/src/lib.rs:2013` calls `range(part: None)` before it compares sizes, and `cobaltite-llvm/src/emit.rs:2092` does the same with `place`. Case: `MOVE LC(FUNCTION NUMVAL(Q(1:N))) TO M G`, all but G in LINKAGE, Q PIC X(10) called with 2 bytes, N = 2. 296 gives 33 in MF, IBM and ISO 1985; new: "Q goes up to byte 10, but the program was called with something of 2 bytes". Java's `copyFits` has no such look, so the ways differ. Take the start from the part, and add a row.
3. **The guide tells a stop that does not happen.** `move-subscripts.md`, "A part behind the end of its item" (en, zh, ja): "`MOVE L(1:N) TO M G` stops before `M` is changed". For the program of WHN-181, `ir` (296, MF and IBM) shows one operation, `M, G := L(1:N)`, and the patch does not change that grouping: no copy, no stop. By the same grouping, the stops of WHN-186 and 187 are wrong too. I report it although the rows wait, because the text ships now. The function-argument case (185, 188) stays.
4. **`other-results.md:13` (en, zh, ja) is wrong for GC.** It says for all dialects that a MOVE which changes "the sender itself" gives all receivers the old sender. GC reads a plain item again (WHN-130: G5 = 11352).
5. **Guide, "These stop too":** the WHN-180 line does not say that the program ran before and gave `11111 `, nor that its remedy gives another result. No case runs the remedies for WHN-180 and 173, and `the_guide` does not compare the quoted messages.
**No finding, by reading:** order of the hold and the first operation; `check_turns`; CORRESPONDING groups; IBM fill in run, compiled and Java; `can_share` against `can_touch`; Java parts and one value per function (GC STRING is refused before it matters); refusals 091, 173 and 180 have a test at their place. A MOVE without LINKAGE gets no copy unless a receiver can change its sender; with a LINKAGE receiver before another kind it does (the root of point 1).
**Not checked:** `results_of_run`, any test run. The guide was edited at 02:45, after code.patch (02:42): in the patch the 173 and 291 lines lack `ISO:1985` and the reason. Make a new patch.
**Outside the task:** nothing.
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
