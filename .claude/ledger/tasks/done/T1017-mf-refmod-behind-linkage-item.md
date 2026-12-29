---
id: T1017
title: Micro Focus: reference modification behind the end of a LINKAGE item, inside its memory, is refused
short: MF：LINKAGE 项之后的部分引用被拒绝
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1017-on-296
branch: t1017-arguments-of-sections
depends: [T1009]
claims: [crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 100
actual_min: 175
batch: 297
updated: 2026-12-30 05:28
---

## Brief

Vendor examples use the bytes behind a PIC X of LINKAGE, as in call-area(1:64), without any directive; we stop (L(1:64) is not within its 1 characters). By default Micro Focus does not check (HRLHLHCLANU045F005: the result is undefined); SSRANGE 2 and 3 check it (HRCDRHCDIR6Q). Decision of the PM: a part of a LINKAGE item runs by default when it stays inside the memory at that address (the item passed with its whole level 01, or a block of CBL_ALLOC_MEM); with SSRANGE 2 or 3 it stops; what leaves that memory, or a WORKING-STORAGE item, stays refused as today. The data flow (graph) counts the bytes really touched or says unknown. Evidence: c801085f7, docs/evidence/micro-focus.md#mf-refmod-beyond. Case table first, in run, compiled and Java; Affected.

## Log
- 2026-12-30 03:29 runtime-engineer (code): review 11: how the arguments of the unit-test routines are passed counts too, LKP-204; since-join-2.patch renewed; given_away 29/29 (t1017-j7.log).
- 2026-12-30 03:28 runtime-engineer (code): code review 10: the routines of SQLLIB count only with Pro*COBOL and with their number of arguments, those of the unit tests with theirs (`fits_answered`); LKP-201 to 203. since-join-2.patch, on top of since-join.patch, which is joined. Log t1017-j6.
- 2026-12-30 03:20 runtime-engineer (code, for the join): storage_which_is_given_away_hrlhlhexam04 was red by its new lines for LKP-162 (a58d90bb1): the table of T1009 was in the tree, but given.rs did not ask it. Now it does (`given::stays_in`, `sets_address`), by the passed design; so LKP-131, 139, 142, 146, 162, DFL-816, 818 have their tests. LKP-142 names its item SB (SD is a reserved word). since-join.patch; logs t1017-j1 to j4. Found, not T1017's: the join's run refuses DELETE FILE with an internal error (when.rs has no deleteFileStatement), and reads has no line for dfl821.
- 2026-12-30 02:57 runtime-engineer (code, for the join): TABLE-504, 508 were a fault of `parts::beyond` (literals within all occurrences of a group with OCCURS DEPENDING ON counted as beyond it), corrected, LKP-199. Found with flow_trace: since the correction of AS (code review 4) the graph had no `USES` with `update` of A in INVOKE A AS C; corrected by `is_sent_to` in `is_passed`, LKP-200; the address after RETURNING has its role in the run record. known.tsv: the line `invoke` is for two programs only. Not T1017's, red on 7a0f8e395 and 83106ab44 too: flow_trace oo-system-handler-status-mf, coverage jacoco_report_maps_to_the_cobol. Logs t1017-r17 to r21, r18-base, r18-t0886.
- 2026-12-30 01:52 runtime-engineer (code): code-review-5.md and design-review-late-rows.md: LKP-186 to 198 (RETURNING), STF-123 right in Java, STF-423, a national item in java programs.rs; guide directives.md (SSRANGE) and other-results.md in en, zh, ja with tested examples; commit-message.txt. Java refuses LKP-191 and STF-423 before the run. gui_texts ran in the pool with Node.js fetched there. results_of_run: the same 80 differences as on 83106ab44 (t1017-results-base.log, t1017-results-mine.log). Logs r11 to r13.
- 2026-12-30 01:39 runtime-engineer (code): code-review-4.md, points 1 to 5, and the four red run cases; code.patch and design.patch renewed, not committed. New rows LKP-182 to 185 and one sentence each on LKP-085, `keyword_after` and the desktop application in mf-linkage-parts.md: the design reviewer has not seen them.
  - All four run cases were T1017's own, never run before. LKP-085: the item of RETURNING got only its own bytes (interp `place_returning`, llvm `call_found_to`), now to the end of the record (`end_of_returned` in ir calls.rs), for INVOKE too. LKP-076: Java now has INITIALIZE of a part. LKP-087, 098: Java refuses these programs before the run (no OMITTED; a copy shorter than the parameter); the rows said yes and now say no, `not yet`.
  - hashes.tsv: the dump read, 8 rows changed, only `checks_part_ends`. reads/not-lowered.tsv without dfl274, 299, 326.
  - Tests: logs/unit297/t1017-r8.log, r9, r10. gui_texts skips in the pool (no Node.js there); its 7 messages in zh and ja were compared here with the real function.
  - Correction to the report of 01:09: the precheck was still running then. Its steps results and tests failed too (options_dump, usq137, reads and others); not run again since.
  - call_cases CALLS-1043 and CALLS-947 are red: private access in the Java made for them; red before these changes too (t1017-r2.log), T0886's cases.
- 2026-12-30 01:09 runtime-engineer (code, taken over): points 1 to 5 of code-review-3.md and LKP-165 to 181 are in the code, each row with its test; code.patch and design.patch renewed (on b2e5eb195, not committed; the four base fixes of the PM are not in them).
  - Mine besides: LKP-165 and 166 name the item GD, as SD is a reserved word and the statement was not understood; `is_micro_focus` of semantics and graph is now the property `gives_storage_around_items` of the settings (dialect_questions had 5 new questions); a line in three_ways/differences.tsv (CBL_TOUPPER in Java); INVOKE AS, compared addresses and contained programs in the guide (en, zh, ja).
  - logs/unit297/t1017-r7.log, t1017-precheck.log; the same tests on the base alone: t1017-base.log, t1017-base2.log. Red on the base too: linkage_part_cases LKP-076, 087, 098 (Java), LKP-085 (run and compiled), reads (dfl274, 299, 326 lowered now), check_for usq137, unspecified uca066, rules unspecified UAR020, design_cases (calls.tsv, PHV-405), dialect_questions (ir calls.rs, taking.rs).
- 2026-12-30 00:30 runtime-engineer (design): design-review-after-code.md: AS OBJECT in LKP-165, 166; LKP-167 without FREEMAIN of an item of WORKING-STORAGE, which the run refuses; new LKP-173 to 181 (scope of contained programs, LINK and XCTL, GETMAIN, an address as an argument in a condition, OB::M and CUSTOM-ATTRIBUTE). Programs tried with cobaltite.296: F(ADDRESS OF QA) and Thing::"go"(QA) are valid by their pages, but the run refuses them as not there yet; F(Z) of LKP-169 too. design-after-code-review.diff renewed.
- 2026-12-30 00:22 runtime-engineer (design): points 1 to 5 of code-review-3.md: INVOKE A AS C (LKP-165, 166), compared addresses and FREEMAIN (167, 168), functions in EXEC SQL (169, 170), a contained program of another file (171, 172); LKP-039 ok by its tests (not run by me). design-after-code-review.diff. The rows are defect until the code has them.
- 2026-12-30 00:13 runtime-engineer (loop 2, code): code, tests, case rows and guide written, K5 to K8 with the review's three points included. NEVER COMPILED, no test run; `ok` in the tables is by reading only. All staged in the worktree, no commit; ~/.cobaltite/patches/batch297/t1017/code.patch (on b2e5eb195). precheck.py text: clean.
  - Where: semantics `given.rs` (what is given away, words, bytes), `uses.rs`, `calls.rs` (`Linker::can_leave`); graph `calls.rs` (`gives`, `linkage_memory`); `analyze.rs`. Tests: semantics `given_away.rs`; `graph_cases.rs`, `graph.rs` (DFL-812, 813), `check_for.rs` (guide, LKP-122), `linkage_part_cases.txt` (LKP-001, 083).
  - Older graph cases corrected by the page: DFL-490, 491, 556, 794, 795, 799 (797: its row only); DFL-798 is in the new folder `mf-inside`. The old incremental test and `parts_beyond_a_parameter_hrlhlhexam04` are replaced.
  - Waits for T1009: LKP-131, 139, 142, 146, 162, DFL-816, 818. LKP-142 is not in the task's list, but SD gets words as long as each routine is "not known". One place asks the table (`stays_in_arguments`); `ADDRESS OF L` as an argument of a routine has a comment in `find`. `misused` for names in items is needed only then. Waits for T1141: LKP-153, DFL-834.
  - Look at first at the machine: LKP-001 (`RETURNING ADDRESS OF` in run and compiled was only read); DFL-835 is not lowered (`F is not a program`), so it has a line in reads/not-lowered.tsv.
  - Design silent, taken as the code has it: `INVOKE item AS class "m"` is told as the method; a program within a program of another file counts as found in the graph and not in lint; `IF ADDRESS OF A = P` counts as taking the address.
- 2026-12-30 00:05 runtime-engineer (design): three points of design-additions-review.md: LKP-164 new (a section used as a function gives nothing away and is no reason), `Given`/`Ended` of T1009's table named, LKP-157 and 162 with a positive control (D), state defect; 162 waits for the table. design-additions.diff renewed.
- 2026-12-30 00:02 runtime-engineer (design): K5 to K8 of it/B297.md: LKP-160 to 163, DFL-835 new; LKP-001 and LKP-083 run with r and c, Java refuses; their two limits are gone. design-additions.diff, on design-simple-rule.patch; unstaged in the worktree. No tests. Open: the column `address` of T1009 has to tell SQLADR from CBL_ALLOC_MEM; LKP-157 needs a reason to leave in its project, or it passes without the rule.
- 2026-12-29 23:41 runtime-engineer: review of 23:39: the storage root joins the files of one SAME RECORD AREA already (DFL-819 needs only the bytes); new folders are named in FOLDERS. No row changed. design-simple-rule.patch renewed, difference in design-simple-rule-round6.diff.
- 2026-12-29 23:34 runtime-engineer: another agent writes the code. No code was begun, so there is no code-begun.patch. Design completed ("Where it is in the code"); LKP-129 corrected (cobaltite.296: a use of A silences remarks on what redefines it); LKP-156 to 159 new. The design changed after its pass: look again.
- 2026-12-29 23:28 runtime-engineer: review 7: a routine gives its argument away unless the table of T1009 proves that it stays in the item; MQI, DL/I and OpenTP1 are not known until T1141 (then LKP-153, DFL-834 change to no words). LKP-150 to 155, DFL-830 to 834. design-simple-rule.patch renewed.
- 2026-12-29 23:12 pm: decided: LKP-121 keeps DAT001 with "unless T …" (the remark says what is not known); ADDRESS OF stays in this task (same place in the code, found.md line B is closed by it)

- 2026-12-29 22:18 pm: moved onto main 6ca964923 tonight without a machine.
- 2026-12-29 08:55 grammar-engineer: paused for T0968. Code of run, compiled, Java, graph and lint written, never compiled; case file, table, design page and guide not yet; ~/.cobaltite/patches/batch294/t1017-wip.patch.
- 2026-12-29 09:52 grammar-engineer: table corrected by all points of the review, code of run, compiled, Java, graph and lint, tests, guide (#ssrange with "who is affected", 3 languages) and design page written; nothing compiled or tested. ~/.cobaltite/patches/batch294/t1017.patch on 6392beb6e. At a machine: hashes.tsv, then call_cases, java, llvm, interp, guide tests. At the merge: `part_checks` of T1017 and `checks_bounds` of T1049 are both set by SSRANGE, keep both; graph FORMAT 23 is also set by other trees of the batch; the evidence #mf-refmod-beyond is in t0997-mf-research.

- 2026-12-29 21:12 pm: not in batch 296 (its patch batch294/t1017.patch was never joined). Batch 297: bring it onto main 6ca964923, renumber the rows, compile.

- 2026-12-29 22:33 runtime-engineer: on main (base 5d6c02abe = 6ca964923 and a ledger commit), uncommitted in ../koopa-rs-t1017-on-296, never compiled, no test run. Patch, commands: ~/.cobaltite/patches/batch297/t1017/ (`t1017.patch`, `tomorrow.sh <machine> first`, then `rest`; `tests-for.txt` is the output of tools/dev/tests-for.py 5d6c02abe). precheck.py text and notes: clean.
  - Merge: SSRANGE sets `part_checks` and `checks_bounds`; graph FORMAT 25; dfl460-465 of T1017 are now dfl794-799; lint DAT014; library-refusals.txt has 48 lines.
  - Found by reading and corrected: Java refused a part of a LINKAGE item with an unknown length as an argument (`CALL "T" USING L(I:N)`, which main translates): the parameter is now the storage from there on (`Cobol.shareFrom`; LKP-078, 099). `BY CONTENT L(3:4)` was cut to the size of the item (LKP-097); with a length which only the run knows the copy has the size of the item, and a part beyond it stops (LKP-098). Parts which can overlap (URR061, LKP-094) and RETURNING behind the storage (LKP-095, 096).
  - Not looked at: speed was only read, not measured. In Java, records which such a part is of are areas now, also where the part stays inside the item.
  - T1118: when both are joined, drop the explicit `calledWithout` check in `Cobol.behind`; `Area.storage(root)` of T1118 tells it (`CalledWithout`), at the same moment, with the same words and the right line. Both touch calls.rs, sent.rs, statements.rs, strings.rs and texts.rs of cobaltite-java, in other places.

- 2026-12-29 22:46 runtime-engineer: points 1 to 8 of the review corrected by reading, on refs/join297/1 (83106ab44), uncommitted in the worktree, never compiled, no test run. ~/.cobaltite/patches/batch297/t1017/: `t1017.patch` (on 83106ab44), `tomorrow.sh <machine> first`, then `rest`; `t1017-on-5d6c02abe.patch` is the state which was reviewed. precheck.py text and notes against 83106ab44: clean. No id of the joined tree is taken twice.
  - 1: `fits` lets a part through as `shared_storage` does (LKP-101). 2: `L(1:N)` of a group with OCCURS DEPENDING ON, read and set (LKP-102, 103). 3: internal error. 4: `piece_behind` finds the piece in the program which has the record, or refuses as an internal error (LKP-104, 105 for 6).
  - 5: LKP-031, 108 (SSRANGE in one source), 064, 084, 088 (DFHCOMMAREA(1:EIBCALEN), test in cics.rs; Java has no EXEC CICS), 079 (a part is refused as host variable of Pro*COBOL, 7-3; test in sql/cases.rs). Still without a test: 067 to 070 (other dialects, LINKCHECK) and 109 (parameters of the first program, split from 088).
  - 7: sections with parameters know the end of the storage in Java; a part as their argument too (LKP-106, 107). 8: guide says old result and new result.
  - T1118: the `calledWithout` check of `Cobol.behind` is dropped.

- 2026-12-29 22:51 runtime-engineer: second review, ~/.cobaltite/patches/batch297/t1017/on-join2.patch on refs/join297/2 (78df6b241), staged in the worktree, never compiled. Parameters of sections stop at the item (LKP-106, 107). Passed whole to a program they go on (LKP-110, 111): only this reaches what Java has for sections (`sections_pass_behind`, `passes_pointed` of `find_behind`), the rest of it is out. An argument of a section with OCCURS DEPENDING ON is refused in Java with its own message (LKP-112, 113). precheck.py text and notes: clean.

- 2026-12-29 23:11 runtime-engineer: design and tables after review 4, no code: ~/.cobaltite/patches/batch297/t1017/design-on-join3.patch on refs/join297/3 (b2e5eb195), staged on branch t1017-arguments-of-sections. design/mf-linkage-parts.md, "Check, lint and graph": five rules, to which each row points; new rows LKP-114 to 124 and DFL-800 to 809. Seen with cobaltite.296: the false DAT001 is there for a section, INVOKE and ADDRESS OF (the last is the line of found.md on SET ADDRESS OF L). The new rows are `defect` or `no-test` without a test until the code is written. precheck.py text and notes: clean.

- 2026-12-29 23:17 runtime-engineer: design and tables of the simple rule, no code: ~/.cobaltite/patches/batch297/t1017/design-simple-rule.patch on refs/join297/3 (b2e5eb195), staged on t1017-arguments-of-sections; it replaces design-on-join3.patch, which stays for T1139. LKP-114 to 136, DFL-800 to 813; changed: LKP-039, DFL-490, 491, 556, 794, 795, 797, 799. DFL-798 needs a project of its own, as others of the folder `mf` have a CALL which is not found. The code takes out the walk which is there (`Effect::behind`, `if_none_behind`, `records` and `linkage_memory` of the graph). precheck.py text and notes: clean.

- 2026-12-29 23:23 runtime-engineer: library routines in the design (review 6), no code; the same file design-simple-rule.patch, renewed. Lint and graph ask the table of T1009, so T1009 comes first: they need "a length tells how many bytes, also behind the item" with the argument that has it, and "address given out". LKP-137 to 149, DFL-814 to 819. Classification of the routines as input for T1009: ~/.cobaltite/patches/batch297/t1017/routines-for-t1009.tsv. Seen with cobaltite.296: DAT001 for CBL_TOUPPER (item, literal 2) and SQLADR, DAT003 for CBL_OR, whose run gives QD a value. precheck.py text and notes: clean.

- 2026-12-29 23:43 runtime-engineer: loop 2 begun, code from the passed design; no machine.

## Time
- 2026-12-29 08:27 → 08:55 grammar-engineer (writing, 28 min, no machine)
- 2026-12-29 09:39 → 09:52 grammar-engineer (docs, tests, patch, 13 min, no machine)
- 2026-12-29 22:15 → 22:33 runtime-engineer (onto main 6ca964923, no machine, 18 min)
- 2026-12-29 22:38 → 22:46 runtime-engineer (points 1 to 8 of the review, onto refs/join297/1, no machine, 8 min)
- 2026-12-29 22:49 → 22:51 runtime-engineer (second review, onto refs/join297/2, no machine, 2 min)
- 2026-12-29 23:05 → 23:11 runtime-engineer (design after review 4, no code, 6 min)
- 2026-12-29 23:14 → 23:17 runtime-engineer (design of the simple rule, no code, 3 min)
- 2026-12-29 23:20 → 23:23 runtime-engineer (library routines in the design, no code, 3 min)
- 2026-12-29 23:25 → 23:28 runtime-engineer (given away as the default, table of T1009 named, no code, 3 min)
- 2026-12-29 23:28 → 23:34 runtime-engineer (read the code for loop 2, design completed, no code written, 6 min)
- 2026-12-29 23:39 → 23:41 runtime-engineer (one sentence and FOLDERS, no code, 2 min)
- 2026-12-29 23:59 → 2026-12-30 00:02 runtime-engineer (design, K5 to K8, 3 min)
- 2026-12-30 00:04 → 00:05 runtime-engineer (design, review of the additions, 2 min)
- 2026-12-30 00:20 → 00:22 runtime-engineer (design, points of the code review, 3 min)
- 2026-12-30 00:27 → 00:30 runtime-engineer (design, second review of the additions, 4 min)
- 2026-12-29 23:43 → 2026-12-30 00:13 runtime-engineer (loop 2, code), 30 min
- 2026-12-30 00:20 → 00:34 runtime-engineer (code after review 3; session ended), 14 min
- 2026-12-30 00:41 → 01:09 runtime-engineer (takes over the code after review 3), 28 min

## Result

Waits for a machine: nothing is compiled. Not yet: Java alone without the callers (LKP-093), Java with less behind the part than the parameter has (LKP-100, stops at the CALL), BY CONTENT with an unknown length beyond the item (LKP-098), HRLHLHEXAM04 as it is (LKP-001).

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-linkage-parts.tsv` (40), page `design/mf-linkage-parts.md`, evidence `#mf-refmod-beyond`; commit 514711675 in `t0997-mf-research`. New: a literal length on a LINKAGE item is a warning of the vendor (COBCH1111, "Processed as written"), so our refusal before the run has to go too. In Java the parameter has to be a `Cobol.Area`.

## Review 1 (RETURN)

**T1017 case table (514711675): RETURN.** The direction is right and the pages support the decision. Nothing was built. I read pages and code, and ran the older main binary and cobc 3.2 on scratch programs.

1. **LKP-029 is wrong by release.** `SSRANGE` without a number means `"2"` only on pages that list 1 to 3 (VC 3.0; ED 3.0 and 4.0 for VS 2017; all from 5.0). HRCDRHCDIR6Q of 2.1 to 2.3 U2, of ED 3.0 and 4.0 for Eclipse, and rhcdir6q of 5.1 list only 1, "negative or zero". Split into: plain `SSRANGE` at 2.3 U2 and at 3.0; `"2"` before 3.0 (UDI073, refused by default and at `unguaranteed`); `"3"` before 3.0 (refused).
2. **LKP-028 and 030 are half rows.** Add `"1"` with 0 or a negative length (error 153 on the 2.x pages). In 030, Java refuses some `"3"` parts as not yet: name its message. The settings keep only `allows_empty_parts`, so levels 1 and 2 cannot be told apart today; put this in the design.
3. **LKP-032:** BOUND and CHECK are right. Add NOBOUND after `SSRANGE"2"`, LINKCHECK (set by CHECK; error 203 for a missing LINKAGE item, touches LKP-020) and CHECKNUM (numeric contents only, no effect).
4. **LKP-025 rests on the forum post alone.** COBCH1111 speaks only of "an item beyond the end of a table". Say so in the source. Add literals with `"2"` and `"3"` (error), a literal start `L(5:2)`, and a literal that leaves the memory (stops in the run).
5. **LKP-035 is wrong for GnuCOBOL.** cobc without `-debug` prints all ten bytes for `L(1:N)`, with a warning; we stop. With `-debug` it stops, and it refuses the literal forms `L(1:10)` and `L(3:2)`. Make GC a row of its own, as a defect or a new task. All dialects share `reference_part`: IBM and ISO 1985 stop today too; add rows for them, Fujitsu, Hitachi and RM.
6. **End of the memory, run and compiled: sound.** `argument_range` already gives the end of the level 01, and a pointer gives the end of its piece or block. BY CONTENT and BY VALUE copies are exactly as long as the argument (HRLHLHDPF602). Only the check against the item has to go.
7. **Java needs rows of its own.** Parameter as `String` and as `Cobol.Area`; caller and called program translated separately; CALL of a name in an item; copies; an argument shorter than the parameter. `shifted` and `within` work on the root area, so the limit must be the level 01, not the root. Give the message where the translation refuses.
8. **Behind the end:** LKP-007, 008, 018 and 065-byte cases need the exact message, and proof that nothing was changed or shown before the stop. Add N = 999999999999999999, so that no addition overflows in compiled code or Java.
9. **Graph, LKP-038 and 039, name no output.** Today: `CALL "s" USING B N`, where `s` moves to `L(N:2)`, then `DISPLAY C` (C stands behind B). The graph has no edge from the CALL to C and no `unknown`. Expect: the statement names L, never a neighbour as a fact; in the caller, C and the other items of that level 01 are `unknown`. Add an exact literal part, and check and lint (unset, never used) in the caller.
10. **Missing places:** BASED items outside LINKAGE (same `Area::Based`; LKP-033 seems to exclude them), GLOBAL LINKAGE items in a contained program, ENTRY, method parameters, RETURNING items, REDEFINES in LINKAGE, OMITTED, STICKY-LINKAGE, parameters of the first program, DFHCOMMAREA, an argument with OCCURS DEPENDING ON, and one item passed twice.
11. **"As today" is no expected result** (LKP-019, 020, 026, 027, 033 to 036): write the message or output. LKP-036 has none at all. LKP-037 has eight uses in one row and LKP-012 three storages: split them. In LKP-005, N = 2 today shows a length of 0 or less in the message.
12. **LKP-001:** cite an edition that already has `link-size` (ED 10.0 ja) and use its program unchanged. In `run`, `no` means "refused as not yet"; rows not tried are `read` or `not looked at`.
13. **Guide:** programs that stopped now run, and literals change from error to warning. Name the page in docs/using and its tested example.
14. **For cases.md:** "A directive given without its value: what does it mean in each release?" and "A message page cited for a rule: is it about this construct, or about a neighbour (table, reference modification)?"
- 2026-12-29 22:40 pm: first review of the code by reading, before the compile.

## Review 2 (RETURN)

T1017 code review: RETURN. By reading only; nothing was compiled or tested, so compile, tests, `hashes.tsv` and precheck are still open.
No fault found by reading in run, compiled code (inline paths only without a part), rules and settings, check, graph, or the en/zh/ja guide. Other dialects are untouched. The faults are in Java and in missing rows. Paths are under /home/demo/Workspaces/koopa-rs-t1017-on-296.

To correct here, found by reading (what .296 shows is named):
1. crates/cobaltite-java/src/calls.rs:1088 (`fits`, used at 1123): a CALL by a name in an item still needs `p.size <= a.place.size`. Example: `call s using l(1:n)`, L PIC X(2), N = 4, S = "T", K of T PIC X(4). Run and compiled go on; Java makes `case "T" -> throw … cannot be called here` (seen in the code .296 generates; `fits` is not changed by the diff). `shared_storage` was relaxed, `fits` was not. LKP-078/099 have only a literal name, LKP-091 only a whole item. Not in Known limits.
2. crates/cobaltite-java/src/pointers.rs:413 (`based_part` gives None with `cut` or `slides`), then texts.rs:238 and 320: a LINKAGE group L with `T OCCURS 1 TO 5 DEPENDING ON C`, `L(1:N)` beyond the present length. Run and compiled go on to the end of the argument; Java stops at the item (.296 generates `substring(0, 1 + occurrences)`). No row (LKP-089 has the ODO only in the argument), not in Known limits. Correct it, or refuse it at translation and tell it.
3. crates/cobaltite-java/src/texts.rs:405: I found no usual program that reaches this refusal (`with_part` refuses such texts before; only a literal length of 2^30 or more is left). Remove it or make it an internal error.
4. pointers.rs:136 (`piece_behind`): `unwrap_or_else` hides a failed `piece_code` and takes the size of the argument, so Java would stop at the item where run goes on. A fallback which hides a gap: refuse with the reason, or find the piece.
5. Rows without a test: LKP-031 (SSRANGE"2" in only one of caller and callee) is part of the rule and easy. DFHCOMMAREA(1:EIBCALEN) and host variable `:L(1:N)` are usual programs; test them or say in the row why not. The rest of 064, 067-070, 079, 084, 088 are marked no-test/read too.

Doubts, not proved:
6. For 4: a contained program which passes a GLOBAL WORKING-STORAGE item of the outer one may get there, as `piece_of` searches the records of the inner program. My trial was refused by .296 for another reason. Add a row.
7. crates/cobaltite-java/src/sections.rs:329: a section with parameters given `L(1:N)`: `argument.size < size` is refused, and `shareWith` (last line of `shared_with`) has no end of storage. No row; my trial did not parse.
8. Wording: "Older versions of Cobaltite …" and "are a warning now" in the guide are history; name the old and the new result without it.

Not for this task (already in .296, not made worse):
9. Lint: `SET ADDRESS OF L TO ADDRESS OF A`, then `DISPLAY L(1:N)` reading into the neighbour B: false DAT001 "B is given a value, but it is never used" (seen with .296). `arguments_before` covers only arguments of CALL; by reading, graph does not name the neighbours either. C 4, M 2, R 8, G 2, U 8 = 44 points (M and G are my estimate, not counted).

Proposed line for cases.md: "A size check relaxed for CALL: also the CALL by a name in an item, and items with OCCURS DEPENDING ON, which have a path of their own in Java."

## Review 3 (RETURN)

T1017 second review (78df6b241, join297): RETURN, for point 7 only. By reading; the commit was not compiled. Trials used cobaltite.296.
Points 1, 2, 3, 4, 5, 6 and 8 are met: `fits`, OCCURS DEPENDING ON, the internal error in `part_of`, `piece_behind` without a fallback, LKP-031/064/079/084/088 and 101-105, 108, and the guide in en, zh and ja. LKP-067 to 070 and 109 stay `no-test`, marked so.
1. **Confirmed by reading, LKP-106 and 107 will be red in run, compiled and Java.** A parameter of a section has `Section::Block`, not Linkage (crates/cobaltite-semantics/src/build.rs:335, 1185). `can_leave_item` (crates/cobaltite-ir/src/operands.rs:372) and `beyond` (crates/cobaltite-semantics/src/parts.rs:18) ask for Linkage. So `h(1:n)` in `p section (reference h as td)` still stops with "H(1:10) is not within its 1 characters": .296 says this for the program of LKP-106, and nothing in the commit changes it. LKP-107 stops there too, before it shows `fghij`.
   To correct: decide whether the rule holds for BY REFERENCE parameters of sections. If yes, add them (`is_by_reference_local`) in both places, so that check, lint and graph follow; VALUE parameters and DECLARE items stay out. If no, make both rows stops at the item, and correct design/mf-linkage-parts.md (Decisions, "sections with parameters"). The purpose there says "only items of LINKAGE", which contradicts it today.
2. **Missing row, same place:** the section passes `h` whole to a program with `K(1:N)` beyond it (`call "T" using h n`). Until 1 is corrected, only this reaches `sections_go_beyond` (crates/cobaltite-java/src/pointers.rs:148) and the `pointed` part of `find_behind` (sharing.rs:594). By reading it is right; no row tests it.
3. **Minor, by reading:** crates/cobaltite-java/src/sections.rs:333 refuses every argument with `cut`. A LINKAGE group with OCCURS DEPENDING ON, `perform p(reference l(1:n))`, is refused with "which is shorter than the parameter", which is not the reason. Correct the message, or let it through as CALL does now.
No other break found in `piece_behind`, `find_behind`, `fits`, `shareFrom`, `behind` with `inUse`, `moved_beyond` or `reached`. After 1, the next check is the tests, not a third reading.
Proposed line for cases.md: "A rule by the section of an item (LINKAGE): what do parameters of sections and DECLARE items have? They are `Section::Block`."
- 2026-12-29 23:00 pm: on-join2.patch read, joined (refs/join297/3). Waits for the compile.

## Review 4 (RETURN)

T1017, refs/join297/3 (78df6b241 + b2e5eb195), read against my last return. Nothing was compiled. Trials used cobaltite.296.

**Verdict 1, design and case table: RETURN** (one point)
1. LKP-110 fixes that a section can pass its parameter whole to a program which goes beyond it, and that the bytes behind the argument are then read and changed. The row has `not looked at` for check and `n/a` for graph, and design/mf-linkage-parts.md does not say what check, lint and graph tell there. Its line for graph ("`linkage-memory` at the statement, the CALL and the items behind the argument") does not hold in this case, see verdict 2. Needed:
   - the expected result, with a DFL row for graph and a row for lint, both for an argument in the same program and for a parameter of LINKAGE (`perform p(reference l)`, where the items behind stand in the caller);
   - or a Known limit, but then the output has to say `unknown`: a false "never used" cannot be a limit.
   Missed before: I asked for this row last time and did not name its analysis.

**Verdict 2, code: RETURN** (the same place, by reading)
1. Program: `01 r. 03 a td. 03 d pic x.`; `move "d" to d perform p(reference a)`; `p section (reference h as td). call "T" using h n.`; T shows `k(1:n)` with n = 2. By reading, run now shows `d`, where .296 stops.
   - Lint: "D is given a value, but it is never used [DAT001]". .296 says it, and it stays: `arguments_before` (crates/cobaltite-semantics/src/uses.rs) takes only uses with an `argument` of a CALL, and `a` is an argument of PERFORM. The change makes the remark false, as the program stopped before.
   - Graph: `behind` (crates/cobaltite-graph/src/calls.rs) looks only in the storage of `h`, finds nothing behind it and gives `None`. So neither the CALL nor `d` gets `linkage-memory`. With `perform p(reference l)`, the CALL in the caller and its items are not marked either.
   To correct: follow a BY REFERENCE argument of a section to the CALL which gets the parameter, in both places, with tests.

**Met from my last review**
- Point 1: parameters of sections stop at their end. Design, LKP-106/107 and the guide in en, zh and ja now say the same as `can_leave_item` and `parts.rs`.
- Point 2: rows LKP-110 and 111 are there. By reading, Java has the end of the storage (`sections_pass_behind`, `passes_pointed` in `find_behind`).
- Point 3: the message now names the reason. LKP-112/113: .296 already shows the expected output with `run`, and Java refuses them.

**Last patch and join:** no fault found in Java. No use of `sections_go_beyond` is left; copies BY CONTENT are again as before T1017. No id is there twice, and each case in the file has its row.
Only the compile and the tests can show the rest; I did not try LKP-112/113 compiled.
Proposed line for cases.md: "Storage passed on by PERFORM of a section with parameters: do lint and graph follow it as they follow a CALL?"

## Review 5 (RETURN)

T1017, third design round (design-on-join3.patch, staged on t1017-arguments-of-sections): **RETURN**. Read only; small programs tried with cobaltite.296.

My last point is met for sections which pass to a CALL (DFL-800 to 805, LKP-114 to 118, 123). LKP-121 and DAT010 are clear.

**To change in the design**
1. **Rule 4, `ADDRESS OF`: "each item of LINKAGE which is no parameter" leaves out programs which run today.** In each, `QD` stands behind `QA`, and lint says DAT001 for `QD`. By the text it would stay, falsely, once N = 2 runs:
   - a parameter gets the address: `PROCEDURE DIVISION USING K N … SET ADDRESS OF K TO ADDRESS OF QA DISPLAY K(1:N)`;
   - the item is passed on: `SET ADDRESS OF L TO ADDRESS OF QA CALL "T" USING L N`, where only T has the part `K(1:N)`;
   - the address is that of a section parameter: `PERFORM S(REFERENCE QA)`, in S `SET P1 TO ADDRESS OF H SET ADDRESS OF L TO P1 DISPLAY L(1:N)`. The PERFORM line lists only a CALL, a section and a method. The same holds for `ADDRESS OF` a LINKAGE parameter, where the items stand in the caller.
   Say that any LINKAGE item can get the address, that "goes beyond" includes passing on, and that each line of the table can follow another. Add rows for these.
2. **The walk: "each parameter once" ends, but can lose an argument.** S2 has `PERFORM S(REFERENCE Q2 OF H) PERFORM S(REFERENCE Q1 OF H)`, and S passes its parameter to T. If H is reached first from Q2, the way from Q1 is skipped, and Q2 in the caller's argument is not seen as behind. Take each pair (parameter, item or place in it) once: it still ends, as the items are finite. `given_away` must give all arguments, not "the argument" (DFL-804 has two). Add this row; LKP-116 covers only the end.
3. **"In its level 01" leaves out other descriptions of the same storage**: `01 R2 REDEFINES R`, or a second record of an FD. `CALL "T" USING A` with A in R, and Z in R2 behind it: `arguments_before` (uses.rs:1961) compares the record, so by reading DAT001 for Z stays falsely. Say "in the same storage" and add a lint and a graph row. Also add a lint row for a GLOBAL item whose CALL is in a contained program: line 1961 takes only uses of the program itself. Missed before.
4. **LKP-121 is not complete:**
   - DAT002 and DAT003 can be wrong in the same way (`CALL "T" USING A DISPLAY D`): give their words;
   - which words come with two unknown programs;
   - no such words for a library routine whose effect is known (`CALL "CBL_TOUPPER" USING QA …`).
5. **Incremental analysis:** by rule 4, a part in one source changes the marks of `ADDRESS OF` and INVOKE in others. Add a row: the called source changes, the unit with `ADDRESS OF` or INVOKE is reused, and gets or loses `linkage-memory`.

**Your questions**
- Does the walk end? Yes, also for sections that perform each other; but see 2.
- INVOKE without its class: yes, something false can still be told. Methods are found by name in any class. If the class is not among the files, but another class has a method `go` which stays in its parameter, DAT001 stays without "unless". The words must depend on whether the class of the INVOKE is known, not on whether the name is found; also for an object reference without a class, and a class whose parent is missing. Add this row beside LKP-124.
- The graph tells nothing false there, but it is silent, and only the Known limit says so. The gap is older than this task, so it can be a task of its own: C 4, M 2, R 8, G 2, U 8 = 44 (M and G estimated).

Proposed line for cases.md: "Storage given away: can each way (CALL, PERFORM, INVOKE, ADDRESS OF) follow each other, and can a parameter get a new address?"

## Cause of the returns (pm, 2026-12-29 23:14)

The task is about executing references beyond an item; an exact analysis of given-away storage grew inside it. Split: the exact walk is T1139. Here only a careful simple rule for lint and graph, that never tells something false and needs no walk:
- Storage is given away by reference (CALL, PERFORM, INVOKE) or its address is taken, and any source of the analysis has a part that goes beyond an item of LINKAGE, or a receiver is not among the files: every remark DAT001 to 003 on another item of the same storage says that it may be reached so ("unless …"), and the graph gives `linkage-memory` at that statement.
- Nothing is dropped without a word; nothing is followed.

## Review 6 (RETURN)

T1017, simple rule (design-simple-rule.patch): **RETURN**, for one point. Read only; small programs tried with cobaltite.296.

**To change: library routines (rule 4 "A `CALL` of a library routine whose effect is known … gives nothing away"; LKP-131).** Something false is still told without the words, for programs that run today:
- `01 Q. 03 QA PIC X. 03 QD PIC X.`, `MOVE "v" TO QD CALL "CBL_TOUPPER" USING QA BY VALUE N`, N = 2. The run changes QD too (`DISPLAY Q` shows `UV`). With `DISPLAY QA` behind it, lint says "QD is given a value, but it is never used", though the routine reads it.
- `CALL "CBL_AND" USING S QA BY VALUE N DISPLAY QD`, N = 2: lint says "QD is used, but it is never given a value" (DAT003). By the routine's length it gets one; I did not see that in a run, as mine showed nothing I could use.
- `SQLADR` of Pro\*COBOL gives out the address of its first argument (by reading), so it does what `ADDRESS OF` does.

Needed:
- A routine which gets a length for the item, or gives out its address, gives the storage away. It also counts under "When the sources can leave an item", as no source needs a part there. The words fit as they are: `…, which CBL_TOUPPER gets`.
- Routines with neither give nothing away. A literal length within the item can also stay without words, so LKP-131 with `BY VALUE 1` holds.
- Rows: length in an item, literal length beyond the item, DAT003 with `CBL_AND`, `SQLADR`, and one for the graph.

**Your questions, apart from that point**
- **My five points:** met for this rule. LKP-125 to 127 (ADDRESS OF), LKP-128 (two ways through sections), LKP-129, LKP-130, DFL-810 and DFL-811 (same storage, GLOBAL), LKP-121, LKP-123, LKP-124 and LKP-133 (words), DFL-812 and DFL-813 (incremental).
- **INVOKE (LKP-134):** nothing false is left, as each INVOKE counts as a receiver that is not known.
- **Items left out because they share a byte with the one given away:** I looked for a false remark on a group that holds the argument, with six small CALL programs and one with ADDRESS OF. I found none.
- **Words:** right and clear for DAT001, DAT002 and DAT003, and they name the item and the receiver.
- **Incremental:** the design turns the marks on and off, also in reused units. Both sides come from the source alone and are joined at the end.
- **True remarks:** none is lost. Remarks which the present code drops come back with the words.
- **Too many words:** a whole level 01 without REDEFINES gets none, so ordinary calls with whole records stay as they are.

Small, to take along: "or are of one FD" should also name SAME RECORD AREA, whose files share the storage (build.rs:381).
For T1139: nothing new.

## Review 7 (RETURN)

T1017, renewed design-simple-rule.patch: **RETURN**, for one rule of the new section "Library routines". Read only; small programs tried with cobaltite.296.

**To change: the third line of its table, "neither: a fixed number of bytes … → not given away".** It is true only for routines whose run refuses an item that is too short. For others something false is still told:
- **MQI structures, DL/I and OpenTP1:** the run takes an argument up to the end of its record (`argument_range`; mq.rs:56, dli.rs:90, and opentp1.rs, which uses the `Args` of mq.rs). So a fixed structure or a segment goes on behind a shorter item. routines-for-t1009.tsv says `yes` for MQI and DL/I. By the design's third line the same argument is not given away.
- **`not looked at` (CBLDC\*, TP\*, TX\*):** the design has no line for a routine that is in the table with an argument without an answer.

Today lint says DAT003, without more, of the item behind the `MQGET` buffer, and of the item behind the third argument of `CBLDCRPC`.

Needed:
- Third line: "neither, and the run refuses an item that is shorter than what the routine uses".
- New line: "the routine can use bytes behind the item without a length argument, or the table has no answer for the argument → given away". It then also counts under "When the sources can leave an item".
- Rows: `MQGET` with BufferLength in an item, a structure of the MQI in a shorter item, `CBLTDLI` with a short I/O area, `CBLDCRPC`. There is none for these four now.

**Is "not in the table = a program not among the sources" enough for OpenTP1?** Yes for a source of Micro Focus, as long as none of its programs is in the table: each CALL then gives its arguments away and turns the rule on. It is not enough once the table has them half filled, hence the new line.
In other dialects the rule is off (LKP-136), so nothing changes there and such a remark stays without words. That is older than this task: C 4, M 1, R 4, G 2, U 4 = 29.5 (by reading; M and G estimated).

**Spot check of routines-for-t1009.tsv against the code: no wrong line found**
- Text and logic routines: `checked_sizes` compares the length with the storage (`room`), not with the item. `yes` is right.
- `CBL_READ_FILE`, `CBL_WRITE_FILE`: a byte-count over the buffer is refused. I also ran the read with UCA055 at `unguaranteed`: still refused, so LKP-146 holds.
- `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR`, `MFU_ASSERT_FAIL`, `SQLGLM`, `SQLGLS`: they stay in the item. `SQLADR`: gives out the address.

**The rest of what changed is right:** LKP-137 to 145, 147 to 149, DFL-814 to 819, `SAME RECORD AREA`, and the words of DAT003, which now match the message of lint. A user's program with the name of a routine (LKP-148) is told correctly.

## Review 8 (PASS)

T1017, "Library routines" and rows LKP-150 to 155, DFL-830 to 834 (design-simple-rule.patch of 23:27): **PASS**. Read only.

- **My point is met.** An argument is given away unless the table proves that the run stays in the item. A routine or an argument which the table does not have is "not known", never "no". So a half-filled table cannot make a false remark either.
- **The order of the four questions is right.** Question 4 now needs that the run takes only the bytes of the item, or refuses what does not fit. That is what the run does for `CBL_READ_FILE`, `CBL_READ_DIR`, `SQLGLM` and the others I checked last time.
- **MQI, DL/I and OpenTP1:** each argument is given away, and such a CALL turns the rule on for all sources (LKP-155). The four rows I asked for are there: LKP-150, 151, 152 and 154, each with its graph row (DFL-830 to 833).
- **LKP-153 and DFL-834** say that the length is not looked at yet. The words there are too careful, but not false, and both rows change with T1141.
- **Consistent:** the list under "When the sources can leave an item" agrees with the section, also for a known routine with an unknown argument (its third line).

With the parts I found right in the two rounds before, nothing is left to change in the design and its rows. Loop 1 can be recorded as passed.

For the review of the code, I will look first at:
- the default for an argument without an answer, and that `Executed::parameters` and `answered` are the only lists that check, lint and graph ask;
- the remarks which the present code drops (`arguments_before`), which have to come back with the words;
- `linkage-memory` turned on and off in reused units (DFL-812, DFL-813).

## Review 9 (RETURN)

T1017 design (design-simple-rule.patch, 23:34, on b2e5eb195): **RETURN**, for one false sentence. The rows are right.

**False, to correct** (section "Where it is in the code", third point, design/mf-linkage-parts.md): "`first_there` and `storage_root` do not know `SAME RECORD AREA`". They do.
- `first_there` (crates/cobaltite-semantics/src/uses.rs:2248-2254) returns `files[f].first_record`. `record_areas` (build.rs:381-399, called at 340) sets that to the first record of all files in one `SAME RECORD AREA` clause. `storage_root` (crates/cobaltite-graph/src/data.rs:665) is `first_there`.
- Tests already hold it: `same_area_of_a_file_named_record1_hrlhlhpdf20a` (semantics tests/uses.rs:488) and `overlapping_records_hrlhlhpdfb02_hrlhlhpdf20a` (graph_cases.rs:397).
- Tried with .296: `READ F` reaches Z in the record of G (`DEFINES_INTO`), and `G1 OVERLAPS F1`.
- Effect: the coder would build a second way to join these records. The sentence should say that the root already joins them, so DFL-819 needs only the bytes. "`SAME AREA` without `RECORD` is not looked at" is true (build.rs:386).

**True, checked in the code**
- Order: names and remarks are in one loop (uses.rs:69-111).
- PERFORM: `by_reference` (registers.rs:450) is private. Only `add_registers` leads to it, called by backend/src/lib.rs:337 and flow_trace.rs:296, not by check or lint. PERFORM alone is enough: a section used as a function with a `BY REFERENCE` parameter is refused (ir/src/sections.rs:401).
- `overlap` says yes across a REDEFINES (uses.rs:2199-2218).
- Pending: `say` returns `is_certain`, which ends the search (uses.rs:1626-1650, 1675, 1688). `remarks_by_walks` (2411) has the same form.
- What goes and what stays: the names are all there (semantics calls.rs:206, 219, 288, 1882; graph calls.rs:89, 151, 169, 289). `beyond_linkage` (graph calls.rs:70) and the marks of reused units (analyze.rs:619-626) do not depend on what goes.
- `misused` is made in `find`, where only names in literals (or by prototype) are known (calls.rs:431, 442).
- Test folders: each is analysed as one project (graph_cases.rs:231).

**Rows**
- LKP-129: holds with .296 (no remark on Z; DAT001 on Z when A is not passed).
- LKP-158: the bytes are right (E = 1, 3, 5; V = 4), and V catches a coder who takes E as one span 1 to 5.
- LKP-156, 157, 159: agree with the text; read, not run.

**What the coder would have to guess:** nothing else that changes a result. New folders for DFL-798, 816 and 818 also need an entry in `FOLDERS` (graph_cases.rs).

By reading and with .296 only; no cargo, no tests, no files of the repository changed.

## Review 10 (PASS)

T1017 design, round 6 (design-simple-rule-round6.diff, the two changed lines only): **PASS**. I have no findings.

- **What shares a byte:** the sentence is now true. `storage_root` is `first_there`, which gives one root for the records of all files in one `SAME RECORD AREA` (uses.rs:2248-2254, build.rs:381-399). `SAME AREA` without `RECORD` joins nothing (build.rs:386). So DFL-819 needs only the bytes.
- **Programs of the tests:** true. The folders are listed in `FOLDERS` of apps/cobaltite-cli/tests/graph_cases.rs, so each new one has to be named there.

With the previous round, the statements about the code in "Where it is in the code" are checked, and the code can be written from this version. Checked by reading only; no cargo, no tests, no files changed.

## Review 11 (RETURN)

T1017 code review (code.patch on b2e5eb195): **RETURN**, 4 points and 1 on rows. By reading; trees, graph and run tried with cobaltite.296, not the new build. Paths are under /home/demo/Workspaces/koopa-rs-t1017-on-296.

1. **False words in Pro\*COBOL sources** (crates/cobaltite-semantics/src/given.rs:118, `walk` :249). SQL.kg also has nodes `functionName`. .296 shows them inside `execSQLStatement` for `nvl`, `to_char`, `substr`, and `is_of_user` takes each as a user function. One `EXEC SQL SELECT NVL(X,'1') INTO :H` turns `can_leave` on for all sources: DAT001-003 get "unless …" and the graph gets `linkage-memory`, though nothing leaves an item. LKP-132 and DFL-798 fail as soon as such a statement is added. Do not walk into EXEC SQL. Add a lint and a graph row.
2. **Program nested in another file: the graph is silent, wrongly** (crates/cobaltite-graph/src/calls.rs:443, also `is_there` :580). HRLHLHCLANU008: only its container can name it (COMMON: also programs in that container). Tried: `CALL "inn"`, INN inside OUTER of another file: run says `there is no program "inn"`, the graph joins it to OUTER/INN. So the CALL goes to a program that is not among the sources; it is a reason, as lint has it. The summary needs the scope; add a row. The false CALLS edge is older: a task of its own.
3. **`INVOKE A AS C "m"`: A is not given away; silence** (uses.rs:451). The Log says it is told as the method. But no phrase stands before A, so `is_passed` is false, `in_out` is not set and `find` skips it. opfwin (SE 4.0 SP2): the statement "uses the data item as an instance of the cloned class"; clintr0k: `setValue` sets it. So A is given to the method "m". The design needs the line, plus a lint and a graph row.
4. **`IF ADDRESS OF A = P` gives nothing away** (given.rs:121; design/mf-linkage-parts.md:68 "in any statement which takes the address"). HRLHLHPDF60E only compares two addresses (IF, PERFORM, EVALUATE, SEARCH). Now the IF and A's neighbours get `linkage-memory`, and lint names "the address of A". It also hits `IF ADDRESS OF L = NULL` where a longer L2 redefines L. Correct the design first, then the code; one row with a positive control. Doubt, same place: CICS `FREEMAIN DATAPOINTER(ADDRESS OF L)` only ends the address, as CBL_FREE_MEM does (:233).
5. **Rows:** LKP-039 is still `defect` without a test, though DFL-794 to 799 are `ok`. LKP-153 and DFL-834 expect the words that the code gives now, so they need tests now, not with T1141.

**No fault found:** the other LKP-114 to 164 and DFL-800 to 835 rows marked `ok` have their test at its place; those waiting for T1009 are marked so. DFL-490, 491, 556, 794, 795, 799 follow the page, and I found no other older `mf`/`ora` case that should change. Incremental equals whole by reading, tested both ways (DFL-812, 813). Words, bytes of tables, LKP-001/083 and the docs in en, zh, ja are right, but the docs need points 3 and 4.
**Compile:** the errors of the first two checks (`join` in syntax.rs, `unused_half.rs`) are in files outside this patch; check3 finishes without errors or warnings. t1017-unit.log was still running: no failure so far, given_away 15/15.
Doubt: `managedArguments` (:117) has no test for being in a statement, so `CUSTOM-ATTRIBUTE IS X(…)` in a data entry would be a reason too.
For cases.md: "A walk by node name: does the tree of EXEC SQL or CICS have nodes of the same name?"

## Review 12 (RETURN)

T1017 code review (code.patch on b2e5eb195): **RETURN**, 4 points and 1 on rows. By reading; trees, graph and run tried with cobaltite.296, not the new build. Paths are under /home/demo/Workspaces/koopa-rs-t1017-on-296.

1. **False words in Pro\*COBOL sources** (crates/cobaltite-semantics/src/given.rs:118, `walk` :249). SQL.kg also has nodes `functionName`. .296 shows them inside `execSQLStatement` for `nvl`, `to_char`, `substr`, and `is_of_user` takes each as a user function. One `EXEC SQL SELECT NVL(X,'1') INTO :H` turns `can_leave` on for all sources: DAT001-003 get "unless …" and the graph gets `linkage-memory`, though nothing leaves an item. LKP-132 and DFL-798 fail as soon as such a statement is added. Do not walk into EXEC SQL. Add a lint and a graph row.
2. **Program nested in another file: the graph is silent, wrongly** (crates/cobaltite-graph/src/calls.rs:443, also `is_there` :580). HRLHLHCLANU008: only its container can name it (COMMON: also programs in that container). Tried: `CALL "inn"`, INN inside OUTER of another file: run says `there is no program "inn"`, the graph joins it to OUTER/INN. So the CALL goes to a program that is not among the sources; it is a reason, as lint has it. The summary needs the scope; add a row. The false CALLS edge is older: a task of its own.
3. **`INVOKE A AS C "m"`: A is not given away; silence** (uses.rs:451). The Log says it is told as the method. But no phrase stands before A, so `is_passed` is false, `in_out` is not set and `find` skips it. opfwin (SE 4.0 SP2): the statement "uses the data item as an instance of the cloned class"; clintr0k: `setValue` sets it. So A is given to the method "m". The design needs the line, plus a lint and a graph row.
4. **`IF ADDRESS OF A = P` gives nothing away** (given.rs:121; design/mf-linkage-parts.md:68 "in any statement which takes the address"). HRLHLHPDF60E only compares two addresses (IF, PERFORM, EVALUATE, SEARCH). Now the IF and A's neighbours get `linkage-memory`, and lint names "the address of A". It also hits `IF ADDRESS OF L = NULL` where a longer L2 redefines L. Correct the design first, then the code; one row with a positive control. Doubt, same place: CICS `FREEMAIN DATAPOINTER(ADDRESS OF L)` only ends the address, as CBL_FREE_MEM does (:233).
5. **Rows:** LKP-039 is still `defect` without a test, though DFL-794 to 799 are `ok`. LKP-153 and DFL-834 expect the words that the code gives now, so they need tests now, not with T1141.

**No fault found:** the other LKP-114 to 164 and DFL-800 to 835 rows marked `ok` have their test at its place; those waiting for T1009 are marked so. DFL-490, 491, 556, 794, 795, 799 follow the page, and I found no other older `mf`/`ora` case that should change. Incremental equals whole by reading, tested both ways (DFL-812, 813). Words, bytes of tables, LKP-001/083 and the docs in en, zh, ja are right, but the docs need points 3 and 4.
**Compile:** the errors of the first two checks (`join` in syntax.rs, `unused_half.rs`) are in files outside this patch; check3 finishes without errors or warnings. t1017-unit.log was still running: no failure so far, given_away 15/15.
Doubt: `managedArguments` (:117) has no test for being in a statement, so `CUSTOM-ATTRIBUTE IS X(…)` in a data entry would be a reason too.
For cases.md: "A walk by node name: does the tree of EXEC SQL or CICS have nodes of the same name?"

## Review 13 (RETURN)

T1017 design-after-code-review.diff: **RETURN**, 3 points and 3 missing rows. Read, tried with .296; no cargo.
1. **`INVOKE O AS C`, O an object reference: the reason is not on any page, and LKP-165 and 166 rest on a program that is refused.** HRLHLHPDF90D and opfwin 18.2.2 know `AS` only for a data item. .296 says `INVOKE ... AS sends a message to data, but O is an object reference` (ir/src/objects.rs, `invoke_of_micro_focus`). The form that runs is `INVOKE G AS OBJECT "m"` (HRLHLHPDF922IMG), where G can also be `PIC X(4)`, so the usage does not decide. Text: "`INVOKE G AS OBJECT` invokes the method on the object which G refers to; G is not given away, whatever its usage. `INVOKE O AS C` with an object reference is refused by the run; nothing is told of O." In both rows, use `AS OBJECT` for O, once as an object reference and once as `PIC X(4)`.
2. **The scope of contained programs is wrong at two ends** (HRLHLHCLANU008). A `COMMON` program is seen by all programs directly or indirectly in its container, but not by itself or what is in it, unless it is recursive. A recursive one can also name itself without `COMMON`. `Linker::find` (semantics calls.rs:2084) does this. It also finds no contained program for LINK and XCTL, which the design does not say. The new `can_name` in graph calls.rs:466 is asked for these too, so lint and graph can differ. Add a lint and a graph row: `COMMON` called from a sibling (among the sources), from a program inside it (not), and LINK from the container (not).
3. **Addresses:** "gets an address" lacks CICS, as `GETMAIN SET(ADDRESS OF L)` (missed before): add it to that line, with a row.

**EVALUATE: right.** HRLHLHPDF60E names IF, PERFORM, EVALUATE and SEARCH; subject and object both run with .296. Add a row for the opposite: `IF F(ADDRESS OF QA) = 1` passes the address on, so QD has the words `the address of QA`.
**`OB::M(...)`: yes, a row is needed**, lint and graph, as the sources without INVOKE have no other reason: `MOVE OB::"go"(QA) TO W` gives QD the words (`the method "go"`); `CUSTOM-ATTRIBUTE IS X(...)` alone in a data entry gives none.
**Right:** `INVOKE A AS C`, FREEMAIN, EXEC SQL (LKP-169, 170), LKP-039, LKP-171 and 172 as far as they go, T1161 on its own.

## Review 14 (RETURN)

T1017 code review 4: **RETURN**, 3 confirmed defects, 1 red test, 1 docs point. By reading, plus trees and `check` with main's `target/debug/cobaltite` (not the new build). Tree: /home/demo/Workspaces/koopa-rs-t1017-on-296.
1. **`INVOKE A` / `AS C "m"` on two lines: A is not given away, silently** (crates/cobaltite-semantics/src/given.rs, `sent_to`). It drops only blank tokens. In a numbered source the tree has `001500` between A and AS, and a comment line between them is a token too, so the next "word" is not AS. D then has no words in lint and no `linkage-memory` in the graph. Use `counts` of syntax.rs. Add a lint and a graph row with a numbered line and a comment line.
2. **Second answer to the same question, and that one is wrong** (uses.rs:1303 and 1344, `keyword_after` :1443; older, missed before). It looks only at the very next child, which is the space, so its AS branch (`=> Any`, "setValue sets it") is not reached. Tried: `INVOKE A AS C "setValue" USING V DISPLAY A` gives `A is used, but never given a value [DAT003]`, which is false. Both places need one function; add a row for A itself.
3. **Desktop application in zh and ja: remarks with the new words lose their translation** (apps/cobaltite-gui/src/i18n/zh.ts and ja.ts, from :434; missed before). The patterns for DAT001 to DAT003 end with `$`, so a text with `, unless it is reached through …` matches none, and `backendText` returns it in English. Neither the design nor a row names this place.
4. **Red test of T1017's own, not in your list of known ones** (missed before): `options::dump::options_do_what_they_did` (t1017-precheck.log), 8 options. The first is `mf (none) checks_part_ends`, then `SSRANGE`. That setting came with 78df6b241 (join297: t1017), without `crates/cobaltite-rules/tests/options_dump/hashes.tsv`. Read the dump of the 8, then write the hashes.
5. **Docs say too much** (docs/ai/graph-export/README.md, `linkage-memory`, en, zh, ja): storage is given away "by `ADDRESS OF` an item, unless the address is only compared". `SET ADDRESS OF L TO P`, GETMAIN and FREEMAIN give nothing away either (LKP-157, 168, 177). Add "or L gets or loses its address".
**Review 3:** points 1, 2, 4 and 5 are answered; point 3 only for a statement on one line (1 above).
**SD to GD:** confirmed. Input, expected result and pages of LKP-165 and 166 equal the passed design but for that name, and both tests use GD. LKP-167 to 181 are unchanged in those columns.
**No fault found:** `can_name` gives the same as `Linker::find` (container, COMMON, `is_seen_inside`, itself, none for LINK and XCTL; `NAME@unit` and `~n` ids too). `gives_storage_around_items` is the old question under a new name: all Micro Focus versions, no other dialect, SSRANGE rightly not asked. EXEC SQL, compared addresses, arguments in conditions and CUSTOM-ATTRIBUTE are right, with controls. given_away 22/22, graph_cases 22/22, graph 87/87. The guide unused-values.md agrees in the three languages, and its example is tested.
**Not judged:** the four run cases (LKP-076, 085, 087, 098) and their changes in interp, ir, java and llvm, which are not in code.patch. Precheck is also red in design_cases (calls.tsv), unspecified (UAR020) and three_ways `programs_of_the_case_tables` (NUM rows), by the lines shown not T1017's; 37 changed run results are untold, not attributed here.
For cases.md: "A word looked for beside a node: with a line number, a comment line and a line break between" and "A remark gets new words: do the patterns of the desktop application (zh, ja) still match?"

## Review 15 (RETURN)

T1017 code review 5: **RETURN**, 3 points; no wrong result found in the code of (b). By reading and the logs r8, run4, r9, r10; nothing built. Tree: /home/demo/Workspaces/koopa-rs-t1017-on-296.
1. **STF-123 now fails, and no log has it:** apps/cobaltite-cli/tests/strings_cases.txt:1648 has `java refused` and `not yet not supported in Java: initialize a(2:2)`, the refusal which the new branch (crates/cobaltite-java/src/statements.rs:704) removes. Write `right`, drop the `not yet` line, put `yes` for Java in strings-functions.tsv:124, and run `strings_cases`. The branch serves every dialect and section: add a case outside Micro Focus and one with a numeric or national item.
2. **The way of RETURNING has one row, LKP-085** (CALL, item of the caller's own WORKING-STORAGE). Each other branch of `end_of_returned`, `place_returning` and `storage_from` needs a row, in the three ways: the item is a parameter of the caller which got less than its record (the part ends where that storage ends); an item at an address; EXTERNAL; GLOBAL of a program around it; a table element or `R(2:3)`; INVOKE, which has its own code in llvm (`returning_at`); one byte too far, with its message. Design line 40 promises INVOKE without a test.
3. **LKP-185 is `ok`, but its only test was skipped** (r8: "Skipped: apps/cobaltite-gui has no node_modules"). I ran the patterns of zh.ts and ja.ts with Node in a scratch copy: all 14 texts equal the expected ones. `scripts/texts.mjs` itself has not run; run the test once after `npm ci`.
**(a)** Points 1, 2, 4 and 5 of round 4 are answered: one `keyword_after` for both places, with numbered and comment lines (LKP-182 to 184); hashes written, dump test green in r9 and r10; docs right in en, zh, ja. Point 3 is right in the code, see 3 above.
**(b), by reading:** the end is found as for an argument BY REFERENCE. With less storage given, run and compiled end at what the caller got, and Java asks the piece (`pieceFirst`, `pieceSize`). Only programs with `returning_storage` take this way, so other dialects keep their result. An item of WORKING-STORAGE in the called header also keeps its own way. The check of a returned object again takes the item alone (red in run4, objects 115/115 in r9).
**Not T1017's, as far as I see:** `call_cases` is red in r2, run4 and r8 (calls-947, calls-1043: `aArea`/`fArea has private access in S`). This patch does not touch that code, and calls-1043 came with join297 t0886; it is not in your list of known ones.
For cases.md: "A refusal of Java is removed: search all case files for its words behind `not yet`."
- 2026-12-30 05:28 pm: pushed with the second part of batch 297 (cd678f834).
