---
id: T1063
title: Data descriptions - forbidden forms executed
short: 数据描述：非法写法未报
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-c-t1063-slice1
branch: t1063-slice1-code
depends: [T0917, T1157]
claims: [crates/cobaltite-semantics (rules of data descriptions)]
actual_min: 219
progress: 100
batch: 298
---

## Brief

From the audit T0917 (tasks/T0917-*.md, defects with pages; rows in design/cases/data-descriptions.tsv of its worktree). About 45 rows executed without a word. Worst: MOVE to a CONSTANT, REDEFINES past other storage, level 78 LENGTH OF an incomplete group or a later name. Errors of check and run where the page forbids them, per release; docs say who is affected.

## Log
- 2026-12-30 PM: decided on studies/T1063.md: this task is slice 1 (CONSTANT, REDEFINES past other storage, level 78 LENGTH OF, and the constant used before its level 78 entry, found.md N2). 2: refuse. 3: CONSTANT BY REFERENCE a registered point, after the web search. 4: refuse unless a page allows it. Slices 2 to 5 are T1158, STR rows T1159, the panic T1157.

- 12:23 Stopped by order of the coordinator (written work goes to main first). Nothing is committed. The work is uncommitted in the worktree, on 22171cf94, and saved as ~/.cobaltite/patches/t1063-wip/t1063-uncommitted-on-22171cf94.patch.
  - Written, never compiled: crates/cobaltite-semantics/src/forbidden.rs with its calls, 6 new ids of check, about 45 rows of data-descriptions.tsv and data_cases.txt set to refused or ok, 26 new rows DAT-400 to DAT-428, GIV-074.
  - Missing: tests/forbidden.rs of cobaltite-semantics; design/data-descriptions.md; compatibility pages; docs/dialects/typedef.md (VALUE beside TYPEDEF is forbidden in every version); docs/evidence/micro-focus.md; a guide page (en, zh, ja).
  - When resumed: put it on bc23307db or later. DAT-361 and DAT-362 changed there.

- 2026-12-30 00:02 task-investigator: study written, studies/T1063.md. 64 DAT rows and 31 STR rows; cut and decisions in its sections 5 and 9. No code; the worktree is unchanged.

- 2026-12-30 01:06 internal-designer: design of slice 1 written, commit 874c79ee0 in t1063-slice1 (design files, reference lists). design/data-descriptions.md, section "Constants, REDEFINES and names of level 78 which the pages forbid"; 89 rows DAT-480 to 579; programs and today's marks in design/probes/data-forbidden/cases.txt.
  - Run, Java, check and graph were tried with target/debug/cobaltite of 12-29 23:43. Compiled was NOT: libcobaltite_native.a beside it is of 12-28 and does not fit (cbl_called_again is missing). The rows have `read`.
  - Corrections to the study: varying_strings_of_pro_cobol is analysed as IBM and not affected; operands_which_share_storage_... does not turn red.
  - Beyond the decisions: no VALUE is asked for with EXTERNAL (HRLHLHPDF409); two levels of OCCURS under CONSTANT are refused (bfc1742953038379).
  - Not settled, run as today: DAT-576 (pointer to a CONSTANT), DAT-486 (group TYPEDEF with CONSTANT), DAT-518 (record between two of LINKAGE). Not done: DAT-506 (REENTRANT"2").
  - Web search, for a researcher (Micro Focus): (1) may SET ADDRESS OF a CONSTANT linkage item TO ... be written, and may a CONSTANT be changed through a pointer set to its address? (2) REDEFINES at level 01 in the LINKAGE SECTION with another 01 between: valid? (3) TYPEDEF with CONSTANT on a group: is an item of the type constant? (4) any page or example with REDEFINES at level 01 and another record between.
  - The five message pages are in reference/ of the main checkout and in the S3 backup.
- 2026-12-30 internal-designer, round 2: the seven points of t1063-design-review1.md and the three points of the policy are in the design, commit e683d5efc; evidence commit 3a5154aa2 cherry-picked. Rows DAT-600 to 628; points UDT073 (SET ADDRESS OF a CONSTANT), UDT074 (REDEFINES at 01 or 77 of LINKAGE past a record), UDT075 (change of an item of a group TYPEDEF with CONSTANT).
  - Order: T1157 first; this code on top of its end of lower_as.
  - Found: PROCEDURE DIVISION USING K with K a CONSTANT of Working-Storage runs today and changes K (DAT-628); refused by rxe1765796229471 (the argument is moved to it).
  - PROCEDURE DIVISION RETURNING K is refused as the PM decided; no page says that the header sets K. One of Working-Storage is refused already.
  - Compiled was not tried, as in round 1.
  - PM decisions after round 2, commit 3653324e8: PROCEDURE DIVISION RETURNING K in LINKAGE runs (Known limits, DAT-625); UDT073 also for EXEC CICS which sets the address (DAT-629).
  - After review 2, commit ca9820cec: ENTRY USING K of Working-Storage refused (DAT-630; ENTRY USING is refused as not supported today in every way); MOVE TO V(2) refused (DAT-631).
- 2026-12-30 04:23 runtime-engineer: t1063-slice1 merged into t1063-slice1-code, union of five conflicts (not committed yet, its table and docs tests run). forbidden.rs is a draft, not compiled, kept out of the merge; waits for selfcheck/T1063-points.md. Readers listed in selfcheck/T1063-code.tsv.
- 2026-12-30 04:23 runtime-engineer: merge committed, ae88492af; design_cases, docs_contents, every_form, manual_pages, unspecified and rows_and_programs 42/42 in the pool.
- 2026-12-30 05:05 runtime-engineer: code, tests, docs committed; self-check whole; precheck red only in `results`, by gnucobol.rs::corresponding (IBM), which differs on ae88492af too. progress 90: all rows green, the code review is left.
- 2026-12-30 05:19 runtime-engineer, round 2, blocked: all six points are written in the worktree, NOT committed, on 373079059; saved as ~/.cobaltite/patches/t1063-round2. The code of the new point stands as UDT0NN, so one test is red (names_before_their_entries). Not written: registry entry, Java list, inventory, unspecified pages, rows of the point. Needs: the code, 7 row ids DAT, and the word on INITIALIZE (HRLHLHPDF90B excludes "Any identifiers that are not valid receiving operands of a MOVE statement": the constant keeps its value, the program is valid).
- 2026-12-30 05:30 runtime-engineer: round 2 committed, 6a6d003ed; ids of the PM used (UDT077, DAT-670 to 678). Both self-checks whole. precheck red only in `results`, by gnucobol.rs::corresponding (IBM), as on the base.

## Time
- 2026-12-29 11:46 → 12:23 runtime-engineer (37 min), code only
- 2026-12-29 23:43 → 2026-12-30 00:02 task-investigator (study) (19 min)
- 2026-12-30 00:26 → 01:06 internal-designer (design), with a pause
- 2026-12-30 01:08 → 01:16 internal-designer (design, round 2)
- 2026-12-30 04:15 → 2026-12-30 05:05 runtime-engineer, code of slice 1 (50 min)
- 2026-12-30 05:09 → 2026-12-30 05:19 runtime-engineer, round 2 of design and code (10 min)
- 2026-12-30 05:21 → 2026-12-30 05:30 runtime-engineer, round 2, end (9 min)
- 2026-12-30 05:32 → 2026-12-30 06:18 runtime-engineer, round 3, four points, the integration cases and the control of each condition (46 min)

## Result

Round 3, tip 882971195: a test for each condition (69 dropped alone, 22 had none; four parts which decided nothing are gone). Before it 931ec003f (main cd678f834 merged in fee9e95dc): the four points; Q2 (CBL_ALLOC_MEM, DAT-681, 682), Q3 (function of the user, DAT-683, not in Java), cases 41, 47 (1), 56 (DAT-684, 685 and unit tests); File Section parameters (DAT-679, 680). precheck against cd678f834 ok in every step, semantics and interp 2450/2450 with the Java registry test. Not run: Oracle suites, the CICS programs of compile, golden, NIST.


Round 2, tip 6a6d003ed (design and code together), after the returns of 05:09: READ exemption narrowed (DAT-507 to 509, 566); INITIALIZE (DAT-525, 526; not yet: 637, 638); one point for two constants of a name, UDT077 (DAT-670 to 678); R2 (527); remedy of DAT-502 (528); CONSTANT as a word (529, 542, 639); gap around (543); XD (544). Whole semantics and interp 2448/2448, precheck but for `results`.
What of round 1 below speaks of FILE STATUS and of PIC X(K) with two constants as open is settled by this.
Open: `78 J VALUE K`, a name alone, is "not supported: J" also with K before it (older). DAT-525 and 526 are not in Java (older).

Round 1:

Code of slice 1, branch t1063-slice1-code: ae88492af (merge of the design), 9-line message with Changed-results in the next commit, 373079059 (tip).

- Rows: 136 of the slice (DAT-121, 211, 212, 273, 274, 356 to 358, 480 to 579, 600 to 638), 7 new: 632 to 638. All green in run, compiled, Java, check and graph, but DAT-576 (unsettled) and DAT-506 (defect, REENTRANT"2"), which are executed as designed.
- PM decisions of 04:2x: a record which READ fills runs (DAT-634, with the sentence of the page); INITIALIZE by category (DAT-633, 637, 638).
- Beyond the design, written into it: a gap in a program around; the word CONSTANT in a comment and as a data name; silence where the XD rule tells of the name; words of A2 and B1 for addresses.
- With and without the code 19 of 45715 programs of the tests differ, all MF: 8 rows which are meant, 7 programs with the form by accident, corrected (mdv-215 was not in the design's list), 4 only in their messages.
- Logs: ~/.cobaltite/scratch-moved/T1063. Self-check: selfcheck/T1063-code.tsv.

Open:
- gnucobol.rs::corresponding (IBM) gives another output on the joined tree of 297 without a Changed-results line; not of this task.
- `01 CONSTANT PIC X` with dialect MF: the parser takes the name for the clause, so a statement which names the item is refused as "not defined"; MF:VC-2.1 runs it. As before.
- FILE STATUS K and CRT STATUS K with a CONSTANT are refused as the design has it (DAT-566), though the statement does not name them either; READ of a record is not. The PM decides whether both follow one reading.
- PIC X(K) in a contained program with K of the program around and an own K later: takes the outer one, as before; VALUE K there is refused. No page names constant-names in the scope of names.

## Notes for others

- 2026-12-30 05:09 to the PM, needed for round 2: a code for the point "a level 78 of the program around, and an own one of the name behind the use" (073 to 075 are used), and about 10 more row ids DAT. Free in my ranges are 507 to 509, 525 to 529, 542 to 544 and 639, which I use first. Please put both into row-ids.md; I look there before I commit, and take none myself.

## Review 1 (RETURN)

T1063 slice 1, design 874c79ee0: **RETURN**
1. **Gaps ("A gap in the program changes nothing", "Order and helpers").** `01 T. … COPY "missing". 78 L VALUE LENGTH OF T.` would get a sure "not complete there", though the copybook can hold the next item. The same goes for "no VALUE", REDEFINES between, and forward names. With a gap, today's REDEFINES rule (`build.rs:2431`, tried: "uncertain") and T1157 are Unsure. Use Unsure and add a row; run stops at the gap anyway.
2. **USAGE INDEX (5b) is refused with a page that does not say it.** GUID-7F6B6B3B and bfc1742953038379 forbid "index-names", not USAGE INDEX. A LINKAGE CONSTANT group with an INDEX item runs today and would stop. Take INDEX out of 5b, or name a page. In Working-Storage 5f still holds.
3. **Pointer types are incomplete.** The page says "any pointer type", but `Usage::is_pointer()` lacks EVENT-, MONITOR-, MUTEX-, SEMAPHORE- and THREAD-POINTER (HRLHLHPDF40Q). In LINKAGE they pass without a sure error (tried). In Working-Storage they get "give it VALUE", which is the wrong cause. Name them and add a row.
4. **Constant by its type (DAT-485) is only half covered.** `01 V. 02 V1 T.` with T an elementary CONSTANT type: `MOVE … TO V` changes V1 (runs today), and neither rule nor row tells it. SET ADDRESS OF … TO ADDRESS OF such an item is left out too ("first two rows"), without a reason. The remedy "leave CONSTANT out of the type" has no row, and "Programs which change" has no line for the type.
5. **Two remedies cannot be followed.** (a) "put the level 78 behind the next item" in DAT-530, where no item follows: say "or describe an item behind the group". (b) "put its level 78 entry before this one" for SELECT/RESERVE (DAT-559): no level 78 can stand before the Environment Division. For an FD (DAT-551), a 78 right after FILE SECTION is not understood (tried); it works only with WORKING-STORAGE before FILE SECTION. Give each place its own words, and a row for each remedy.
6. **It contradicts T1157.** This design says "The lowering goes on behind such an error to collect the others". T1157 ends `lower_as` before storage at any sure `check.data.*` issue, and all three IDs here are such, including those in the Procedure Division. The place in `analyze_by` and the row numbers do fit. State the order of the two tasks and what is told after the merge. DAT-494 has two messages without T1157's stop ("K has the picture 1" is told today).
7. **`Any` is silent in more places than CALL BY REFERENCE.** Tried with `uses`: `:K` in a PL/SQL block and in EXEC SQL CALL, CICS COMMAREA(K), and `PROCEDURE DIVISION … RETURNING K`. From `uses.rs`: ENTER, INVOKE … AS. "Not here" names only the CALL. List them (source: `tests/reads/any.tsv`), decide each, and add rows for RETURNING of the header and for the PL/SQL block.

Checked and good: both additions (EXTERNAL: HRLHLHPDF409; one level of OCCURS: bfc1742953038379, also in the ja GUID page); COBCH1966, 1982, 1699 and 1700; HRLHLHPDF40K, 40R and CLANU014F005. `Program::uses` is the one source of writers, no second list. I ran the programs of `cases.txt` with `run`: all as marked, except DAT-558, not tried (needs its copybook). My text search of the tests found no further program that changes. Size is fine for one reading.
Not checked: compiled, Java, and graph; T1017's own use of `uses`.
Outside the task: none.
