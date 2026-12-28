---
id: T0915
title: Micro Focus - size error with NOTRUNC, COMP-X to PIC X, comparison of binary and packed items with text, 38 digits
short: MF 数值错误结果和比较
state: ready-to-merge
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0915-mf-numeric
branch: t0915-mf-numeric
depends: [T0891]
claims: [crates/cobaltite-runtime/src/number.rs, crates/cobaltite-runtime/src/statements.rs, crates/cobaltite-ir/src/conditions.rs, crates/cobaltite-java/src/texts.rs, crates/cobaltite-java/src/Cobol.java, design/cases/move-arithmetic.tsv]
size: M
estimate_h: 5
progress: 100
started: 2026-12-29 02:21
actual_min: 108
commits: [8a67af57d, 6c0db4ffa, ce79af35a, 4b75f106a, 1eea484f8, dd41e18b9, 48416f5a8]
updated: 2026-12-29 04:48
---

## Brief
Defects of the audit T0891, by number in its task file ("Defects", with pages and places in the code); rows in design/cases/move-arithmetic.tsv. Defects 1, 2, 3, 8 and 10. 3 also in EVALUATE, SEARCH, PERFORM UNTIL and level 88. 8 also in a release build: is the result silently wrong there?
Every corrected row changes from `defect` to `ok`, in run, compiled programs and Java, with neighbour rows. Other dialects share the code: Micro Focus only, unless their manuals say the same.

## Cases
Rows of design/cases/move-arithmetic.tsv, all in run, compiled and Java (NOTRUNC: Java refuses):
- defect 1: num-199 to 201, 243 to 246, 273 to 275, 277
- defect 2: num-024, 205, 247 to 250, 266 to 268, 272, 276
- defect 3: num-174, 175, 206 to 210, 251 to 261, 269 to 271, 276
- defect 8: num-263, 264
- defect 10: num-194, 195, 262, 265

## Time
- 2026-12-29 02:21 → 02:47 runtime-engineer
- 2026-12-29 03:14 → 03:39 runtime-engineer
- 2026-12-29 03:46 → 04:21 runtime-engineer (35 min)
- 2026-12-29 04:26 → 04:48 runtime-engineer (22 min)

## Log
- 2026-12-29 02:21 runtime-engineer: started; reading the code places of defects 1, 2, 3, 8, 10.

- 2026-12-29 02:38 runtime-engineer: point 1 of the review is no registered point: the vendor's forum gives the result (thread 20793, X(5) COMP-X 1099511627775 to PIC X is 099511627775), docs/evidence/micro-focus.md#mf-binary-beyond-picture. All 47 rows right but num-276 (Java, parentheses), corrected. Machine ends 02:48.
- 2026-12-29 02:47 runtime-engineer: points 1 to 16 of the review of T0891 are in the worktree, NOT COMMITTED: 21 files. Machine is down. For the first commit (points 1 to 5) the table and the cases are in /home/demo/.cobaltite/t0915/; the worktree has the second set too (num-278 to 291).
- Point 6: a case cannot hold a message where the program goes on; the test of T0916 has to check it.

- 2026-12-29 03:39 runtime-engineer: merged main, all green, two commits, precheck ok; state review.

- 2026-12-29 04:21 runtime-engineer: points 1 to 3 and 14 of review 1 done, 247fa695b merged, all green, precheck ok; state review.

- 2026-12-29 04:48 runtime-engineer: the two points of review 2 and both one-line texts done, precheck ok; the state is the PM's (ready-to-merge).

## Result
After review 2 (48416f5a8):
- **Programs which ran before now stop during the run**: a MOVE to characters, or a comparison with them, of a binary item with more digits than its picture. What was shown and written before stays.
- Point 1: new page docs/using/numbers.md (en, zh, ja): who is affected, the message, a DISPLAY item first (keeps all digits), `UAR013=unguaranteed` as an option and in a project. `the_guide_on_numbers_hrlhlhpdfa02` runs its examples in run, compiled and Java, for COMP-5, COMP-X, NOTRUNC COMP (Java refuses it), COMP through a group and through REDEFINES. A record which was read is named in the page and has no test of its own.
- Point 2: `what` has COMP whose bytes were filled through a group, also in Unspecified.java, unspecified-behaviour.md and semantic-rules.md (three languages).
- X(16) COMP-X from 10 ** 38 on: `what` and the message ("its picture or its type has 38 digits"), new row NUM-308 (297 to 307 are of T0916). Title of NUM-294 has INTLEVEL"4".
- Tested on i-0cd464944c086fd77: all 297 rows; rules, runtime (all); java unspecified and filled_binaries; the command: unspecified; workspace check without warnings; precheck against dd41e18b9 ok.

After review 1 (4b75f106a merge of 247fa695b, 1eea484f8, dd41e18b9):
- Point 1: registered point UAR013 (`Number::characters`, `Cobol.digitsOfPicture`). Only a value with more digits than a numeric picture is refused, at the statement; `unguaranteed` takes the last digits with a warning. It counts for COMP under TRUNC too, whose bytes a group can fill (NUM-293). DISPLAY, arithmetic and moves to numbers are unchanged. A case has a part `--- unguaranteed UAR013`: both levels run in run, compiled and Java (NOTRUNC: Java refuses). Rows NUM-266 (X(2) alone), 267, 268, 270, 271, 292, 293. The thread is named with its forum and April 2014.
- Point 2: limit 10^38, NUM-294 and the unit test. Point 3: NUM-295, 296. Point 14: edition line in design/move-arithmetic.md, and an edition in every row.
- The merge brought `design_cases`, so the table has its format: ids are NUM-..., the sources have editions, and `COBALTITE_WRITE_CASES=1` writes the table from the programs.
- `shown_and_in_eight_bytes_hrcdrhcdir73` (cobaltite-java) moved a filled 9(9) COMP to PIC X for Micro Focus too, which is UAR013 now: it does so for IBM and GnuCOBOL only.
- Tested on i-0cd464944c086fd77: all 296 rows; workspace check without warnings; all tests of rules, runtime, ir, interp, java, llvm, native, and of the command compile, semantics, unspecified, two_runs, analyze_sources: only the test above failed, and passed after its correction. precheck of dd41e18b9 against 247fa695b ok. The merge with main has no conflicts (git merge-tree). Not run: golden full, NIST.

Before review 1:
For the reviewer: is the forum thread enough for point 1 of the review of T0891? The digits beyond those of the type are lost without a word, and no point is registered. The thread (docs/evidence/micro-focus.md#mf-binary-beyond-picture, the page in reference/micro-focus/community/comp-x-behavior-20793.html) shows it for X(n) COMP-X moved to PIC X only, and names no version and no author but "Rocketeer". Concluded from it: 9(n) COMP-5 and COMP-X, NOTRUNC COMP, and comparisons (num-266 to 271).
Tested on i-066288a22ad88002b, on the tree of ce79af35a (main b091d87ef merged): all 291 rows; workspace check without warnings; all tests of rules, runtime, ir, java, interp, llvm, native (0 failed); of the command: compile (all dialects), semantics, unspecified, two_runs, analyze_sources (149 passed). precheck of ce79af35a against main: ok, all six steps. The 38-digit unit test also with --release.
6c0db4ffa alone was not run: its code is that of ce79af35a, its table the first 277 rows, whose changed rows were run one session before.
Defect 8 in a release build, by reading, not run: silently wrong before. Without overflow checks 39 nines in COMP-3 of 38 digits wrap to -20847100762815390390123822295304634369, also for an item without a sign. Corrected with checked arithmetic, which no build profile changes.
Found, not corrected:
- run takes a COMP-3 item whose unused half byte is not zero (9(4) with x"12345F" gives 12345), Java stops.
- Java names no item in the messages for zoned and packed numbers that are not valid.
- check remarks "not all compilers can compare" for a binary or packed item and a text in Micro Focus, as MF.toml has no [compare].

## Review 1 (RETURN)

T0915 (6c0db4ffa, ce79af35a): **RETURN**. By reading; the test counts are the author's, nothing was built. Points 1-3 below must change; the rest of the diff is right.
**Must change**
1. **Point 1: the forum thread is enough for X(n), not for 9(n) and NOTRUNC.** For X(n) COMP-X/COMP-5, MOVE and comparison (num-250, 269, X(2) lines of 266), it only confirms HRLHLHPDF40Q ("equivalent to an integer item with ... digits") and HRLHLHPDF60C. Add that it is from 2014, in the Visual COBOL forum.
   - NOTRUNC COMP (num-268, 271) and 9(n) COMP-5/COMP-X (99 COMP-X and 9(4) COMP-5 lines of 266; 267, 270) are "Concluded, not said by the thread" (docs/evidence/micro-focus.md:1632 ff.), yet the rows are `ok` and digits vanish silently (number.rs `characters`). My search of the non-Japanese HTML/txt pages in reference/micro-focus found nothing for or against. HRLHLHCLANU939 lets NOTRUNC items "behave as binary data"; DISPLAY shows a digit more than the picture.
   - Needed: a registered point, refused at the statement only when the value exceeds the picture; last digits with a warning at `unguaranteed`. Test both levels, run/compiled/Java (NOTRUNC: Java refuses); split 266; correct semantic-rules (en, zh, ja) and design/move-arithmetic.md.
2. **Defect 8 is half corrected** (number.rs `get`, Repr::Packed): the limit is i128 (about 1.7e38), not 38 digits. x"10...0F" in 9(38) COMP-3 is still 10^38; MOVE to 9(38) gives zeros silently (main's binary shows it; the patch leaves that path), while Java's `checked` stops. The title of num-264 is false there. Check against 10^38, add this row.
3. **BINARY-LONG etc. against a text** (conditions.rs, `Repr::Native => false`): now told "only an integer can be compared with characters", though it is one. The comment calls these "indexes and counters of the program's own", but lower.rs:2240 makes BINARY-LONG Native. HRLHLHPDFA02 bars moving them to PIC X: say that; add a row.
**The 16 points of T0891:** 2-13, 15 and 16 met. 1 is not (above). 14 only in part: rows with more than 18 digits name editions, the others do not; one line in design/move-arithmetic.md giving the default edition would do.
**Ways and dialects:** rows agree except as in 2; NOTRUNC has no Java. Other dialects unchanged: BY_PICTURE and the comparison are gated on Micro Focus, X(n) digits on `wraps`, set only in MF. Docs en/zh/ja agree, checksum matches, merge with main is clean.
**Later (tasks):** run accepts a non-zero unused half byte (9(4) x"12345F"), Java stops: silent, so high; MOVE BINARY-LONG to PIC X runs against HRLHLHPDFA02 (seen on main); check's false remark for MF comparisons; Java messages without item name; rows 262/264/265 look only for "163", not the name; num-272, 291, 228, 103 are accepted silently without a registered point.
**My slip:** I ran `tools/dev/precheck.sh --help` in the T0915 worktree; it started the real check on the devbox. It has ended, its "text FAILED" comes from my argument, and git status there is clean.

## Review 2 (RETURN)

T0915 follow-up (1eea484f8, dd41e18b9): **RETURN**, for text and guide only; the code is right. By reading, nothing built; counts are the author's.
**Must change**
1. **The user guide does not name UAR013.** Nothing in `docs/using/` (en, zh, ja) has it, though programs which ran on main now stop in the middle of a run. task-work ("Before you report") and cases.md ask for who is affected, the message, what to set, and a test that runs the examples. Give two ways: `--unspecified UAR013=unguaranteed` / `[unspecified]` (last digits only), and, better, MOVE first to a DISPLAY item with enough 9s, then to PIC X, which keeps all digits (as NUM-250 does). Also say in the Result that such programs stop.
2. **UAR013 names too few items.** `what` in unspecified/arithmetic.toml says "COMP-5, COMP-X, or COMP with NOTRUNC", but NUM-293 stops for plain COMP under the default TRUNC, filled through a group. That user gets a message about a directive he does not use. Add "or COMP whose bytes were filled otherwise" there, in Unspecified.java, and in unspecified-behaviour.md and semantic-rules.md (three languages).
**Your questions**
1. UAR013: right. It is asked only when the value exceeds the picture, at the MOVE or comparison; DISPLAY, arithmetic and moves to numbers do not ask it, other dialects neither. Six rows run both levels in run, compiled and Java (NOTRUNC rows 268 and 271: Java refuses). The message itself names `--unspecified UAR013=<level>` and `unguaranteed`.
2. `shown_and_in_eight_bytes_hrcdrhcdir73`: right, not weakened. HRCDRHCDIR73 says nothing on MOVE to characters, so the old Micro Focus result was only our own output. NUM-293 has the case at both levels; the rest of the test still runs for MF.
3. NUM-294 to 296: supported. 294: 38 digits (HRLHLHPDF40G), 163 by switch F (HRRTRHRTSW0E), and the unit test has 10^38. 295 and 296: HRLHLHPDFA02 allows only numeric or numeric-edited receivers; the refusal of the comparison is concluded from HRLHLHPDF60C, and main refused it too.
Points 2, 3 and 14 of the first review are done; the merge with main is clean.
**Later:** X(16) COMP-X from 10^38 on also gives UAR013, whose text speaks of a numeric picture; the refusal does not name the item; the title of NUM-294 could name INTLEVEL"4" for ED 2.1, as the other 38-digit rows do. The follow-ups of my first review stay open.
