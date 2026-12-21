---
id: T0134
title: Undefined-byte marks follow a MOVE; only a later read is an error (all three back ends)
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 79
progress: 100
state: ready-to-merge
worktree: ../koopa-rs-t0134-undefined-follow-move
branch: t0134-undefined-follow-move
depends: [T0110]
claims: [as listed]
evidence: [IBM 6.4 LR p.403 "Elementary moves", p.405 "Group moves"; docs/evidence.md#ibm-rest-of-area]
commits: [d8342fb7e, 6f03c7047, ed8c6c403, 6b133bd3c, 97ea1caf3]
updated: 2026-12-22 04:26
---

## Brief

From T0110 (tasks/T0110-ibm-rest-of-area-followups.md, Result and Open). IX217A and SQ224A copy a whole record, including undefined rest-of-area bytes, into a WS item of the same length and never look at the copied rest; today the copy itself stops them. More exact rule: a MOVE carries the undefined marks to its receiver, and only a later read of marked bytes is refused. Implement it in the interpreter, Java and LLVM alike (cross-check tests byte for byte), with tests naming the pages; NIST IX217A and SQ224A should then run for IBM (update failures.tsv). Keep the refusal for any real read of undefined bytes. Estimate raw 3 h × 0.26.

Added 2026-12-22 01:58 from the T0110 review (Log 01:58): a group sender moved to a numeric, edited or JUSTIFIED elementary receiver is also a group move (6.4 LR p.405, treated as alphanumeric to alphanumeric) but is not cut by undefined::used; cover it too, with a test. The p.188 REWRITE claim in the options.rs test comment should be pinned by its own case.

## Time
- 2026-12-22 02:07 → 02:47 runtime-engineer (40 min)
- 2026-12-22 03:07 → 03:14 runtime-engineer (7 min; edits began before the first ledger write)
- 2026-12-22 02:49 → 02:57 reviewer (8 min, review, not in actual_min)
- 2026-12-22 03:14 → 03:22 reviewer (8 min, re-review, not in actual_min)
- 2026-12-22 03:29 → 03:31 reviewer (2 min, round-3 review, not in actual_min)
- 2026-12-22 03:23 → 03:28 runtime-engineer (5 min, round 3 tests + commit; code and tests written before 03:23 counted in the session before)
- 2026-12-22 03:29 → 03:46 runtime-engineer (17 min, round 4: CALL leak)
- 2026-12-22 03:47 → 03:52 reviewer (5 min, round-4 review, not in actual_min)

## Log

- 2026-12-22 01:52 pm: created from T0110

- 2026-12-22 02:06 pm: dispatched (user: finish high priority quickly); worktree from T0110 tip b9e66a3f8
- 2026-12-22 02:08 runtime-engineer: started; worktree at b9e66a3f8

- 2026-12-22 02:29 runtime-engineer: code: ir undefined::carries/watched (Program.watched, fixpoint over carrying MOVEs, extents with all occurrences), used() drops the carried sender; runtime Marks::take/carry; interp MOVE carries; LLVM cbl_carry_take/put; Java Cobol.take/carry/carried for MOVE statements, carried target records become areas. Tests options.rs ibm_rest_of_area_carried_by_move + ibm_rest_of_area_rewrite (p.188), java cases UCHAIN/UJUST/UNUMBER/DCARRY, compile undefined-carried-ibm.cbl, runtime carried_marks. check clean. progress 50 (code+tests written; EC2 tests, NIST, docs pending)

- 2026-12-22 02:43 runtime-engineer: EC2: runtime carried_marks 1/1; interp options/gnucobol/programs/outside 74+21+4+68 ok; java undefined_rest_of_area ok after two fixes (Runner shares statics: stale Taken from a MOVE that threw -> Cobol.carried() reset before takes; LLVM declarations of cbl_carry_* were missing); compile compiled_programs_do_what_run_does ok (202 programs). Java group->numeric MOVE converts ('ABC   ' is not a number) where interp moves bytes: pre-existing Java gap, Java cases for it dropped, noted. NIST IX217A ended 6/0, SQ224A ended 3/0 for IBM (IBM.tsv updated; failures.tsv had no rows). Docs compatibility en/zh/ja, native.md en/zh/ja, todo.md (10 stops, two kinds). progress 85 (broad interp/java/NIST java+compile run pending)

- 2026-12-22 02:47 runtime-engineer: cargo check workspace --tests clean; -p cobaltite-interp -p cobaltite-ir -p cobaltite-runtime -p cobaltite-native all ok; java files_and_calls 16/16; NIST 16 programs (IX217A SQ224A IX105A IX121A RL106A SQ107A SQ218A-SQ223A RL206A-RL209A) interp 4/4, Java 16/16 same in GC/IBM/ISO1985, compiled 16/16; commit d8342fb7e; progress 100 (all brief steps)
- 2026-12-22 02:47 runtime-engineer: coordinator notes: no ANSI citation used (IBM pages only); T0129's todo item about IX217A/SQ224A is on branch t0129 (61a329c23), not in this base: delete it at merge

- 2026-12-22 02:57 reviewer: d8342fb7e approve, no confirmed bug. Pages verified in 6.4 LR (pp.174,198,403,405 = PDF 202,226,431,433). Interp/LLVM/Java carry rules agree (Java statement-level; READ INTO safe via cut). Doubts: (1) pre-existing forgetting at ACCEPT/STRING/INSPECT/CALL now also drops carried marks: READ short; MOVE R TO W; ACCEPT S FROM DATE; DISPLAY W was refused at the MOVE, now prints the undefined bytes -> follow-up task; (2) carries also applies to MF ACCEPT FROM ENVIRONMENT items, no MF test or page; (3) todo.md still calls the keep-refusing decision open (user decided); (4) typo "with and with" in files_and_calls.rs comment.

- 2026-12-22 03:07 runtime-engineer: review fixes (Log 02:57): precise forgetting via undefined::forgotten/end_forgotten in interp, LLVM, Java; Program.carries_undefined (false when any not-followed op/end has unknown changes, e.g. CALL) restores the T0110 cut and the refusal at the MOVE; Marks::take refuses ACCEPT ... FROM ENVIRONMENT marks (HRLHLHPDF801); tests options.rs ibm_rest_of_area_forgetting, outside.rs MF MOVE case, java UACCEPT/UACCEPTW/USTRING/DACCEPT/DSTRING, compile undefined-accept-ibm.cbl; typo fixed

- 2026-12-22 03:14 runtime-engineer: EC2: check clean; interp/ir/runtime/native all ok (options 22/22 after splitting long test lines); java files_and_calls 16/16; cli compile 7/7 (all programs incl. undefined-accept-ibm); manual_pages 2/2; NIST 16 programs run 4/4, Java 16/16 same x3 dialects, compiled 16/16; commit 6f03c7047

- 2026-12-22 03:22 reviewer: re-review 6f03c7047 changes requested. Confirmed: (a) empty stray files committed: crates/cobaltite-interp/tests/options.rs.n, crates/cobaltite-java/src/undefined.rs.new; (b) a statement in forgetting checks nothing, and forgotten() clears the marks of its whole item: STRING writes only part of its receiver (6.4 LR STRING execution, p.461) and INSPECT REPLACING/CONVERTING only some chars, and STRING/UNSTRING/INSPECT sources are never checked -> READ short; MOVE R TO W; STRING "X" DELIMITED SIZE INTO W (or INSPECT W REPLACING ALL "A" BY "B", or STRING W ... INTO OUT, UNSTRING W INTO A B); DISPLAY W/OUT prints undefined bytes in run, Java and native alike (the MOVE was refused at b9e66a3f8); (c) End::Leave counts as known, so a called program with its own file carries marks into a LINKAGE (or EXTERNAL) receiver: callee READ F; MOVE R TO LK-X; GOBACK; caller (no file, watched empty) DISPLAY X prints them unchecked. MF HRLHLHPDF801 part, CALL->no carry, docs en/zh/ja and tests fine.

- 2026-12-22 03:31 reviewer: round 3 ed8c6c403: my 03:22 scenarios are fixed and tested in run, Java and native (STRING/UNSTRING/INSPECT inputs checked, no carrying, LINKAGE/GLOBAL/EXTERNAL refused at MOVE, stray files gone); REDEFINES/RENAMES/ref-mod/PERFORM THRU/sections ok (byte ranges, followed ends). Changes requested for one new leak: the CALL of a caller forgets all marks machine-wide, including those carried into a called program's own WS, which persists between calls: SUB (no CALL, own file) call 1 READ short; MOVE R TO W; GOBACK; caller CALL SUB again; call 2 DISPLAY W prints the undefined bytes unchecked (at b9e66a3f8 the MOVE was refused). Fix: CALL forgets only the caller's storage, or a program with a GOBACK/EXIT PROGRAM end does not carry. Pre-existing since T0110, for a follow-up: CALL USING R and RELEASE SR FROM R (Move at a forgetting position) read undefined bytes unchecked; after any CALL a later DISPLAY R is unchecked.

- 2026-12-22 03:52 reviewer: round 4 6b133bd3c changes requested (one Java-only leak). run and native: first program = programs[0] in every path (interp lib.rs:205 refuses a non-program first, native @main calls only p0, unit-test runner re-enters program 0 without forgetting, CICS/DLI start program 0); claim "carrying first program has no CALL" enforced by carries_marks (End::Call/Invoke/Cics, CANCEL, SQL not followed, no forgotten); can_return over-approximates (exhaustive End match, roots entry+ENTRYs+all procedure starts+declaratives+SortBegin/Alter targets, Leave{or} counted). Confirmed: Java does not start at program 0 when program 0 is called: java/src/calls.rs:300-301 gives main() to an uncalled later program and none to a called program 0, while java/src/lib.rs:227 exempts lowered[0] from not_first. Scenario: cobaltite java sub.cbl main.cbl (KSUB first, KMAIN calls it twice), run java KMAIN: KSUB carries R into W, GOBACK, KMAIN CALL forgets all, second call DISPLAY W prints undefined bytes unchecked. Fix: exempt only a program which gets main() (not world.is_called), apply not_first to every called one; add the swapped-order Java group. Docs en/zh/ja ok, tests name "READ statement notes", #[test] placement ok.

## Result

Commit d8342fb7e (branch t0134-undefined-follow-move, on b9e66a3f8).
- Rule: a MOVE whose sender is Kind::Text and every receiver Text or RightText (character moves, and group moves, which the IR already makes Text also for numeric/edited receivers) does not use the sender's bytes; their undefined marks go to each receiver (left-aligned, or right with JUSTIFIED), and only a later use is refused (6.4 LR pp. 174, 198, 403, 405). Elementary to numeric still converts and checks.
- Code: ir undefined::{carries, is_justified, watched}, Program::watched (fixpoint, extents with all occurrences), used() returns Vec<&Place>; runtime Marks::take/carry + Taken; interp MOVE; llvm cbl_carry_take/put (native); Java Cobol.take/carry/carried in MOVE statements, carried-to records become areas (areas.rs).
- Tests: interp options.rs ibm_rest_of_area_carried_by_move (replaces ..._truncating_move) and ibm_rest_of_area_rewrite (p. 188, review doubt b); runtime carried_marks; java undefined_rest_of_area UCHAIN/UJUST/DCARRY and changed UMOVE/UGROUP/USHORT; compile undefined-carried-ibm.cbl. Group to JUSTIFIED/numeric/edited (review doubt a) covered in interp and compile.
- NIST: IX217A ended 6/0/0/0, SQ224A ended 3/0/0/0 for IBM (IBM.tsv); failures.tsv had no rows for them. Java and compiled the same.
- Docs: compatibility.md en/zh/ja (rest-of-area bullets), native.md en/zh/ja (cbl_carry_*), todo.md (10 stops, two kinds).
- Review fixes 6f03c7047: forgetting statements forget only what they change (undefined::forgotten: ACCEPT, STRING, UNSTRING, INSPECT); unknown ones (CALL etc.) clear all and turn carrying off for the program (Program::carries_undefined), restoring the refusal at the MOVE and the T0110 cut; MF ACCEPT FROM ENVIRONMENT marks are refused at the MOVE (HRLHLHPDF801). Tests options.rs ibm_rest_of_area_forgetting, outside.rs, java UACCEPT/UACCEPTW/USTRING/DACCEPT/DSTRING, compile undefined-accept-ibm.cbl.
- Round 3 ed8c6c403 (conservative): STRING/UNSTRING/INSPECT check all they use (receivers too, undefined::forgetting_uses) and count as unknown changes (forgotten None), so a program with them carries no marks; carrying only into own non-GLOBAL, non-EXTERNAL storage (Program::global_storage; LINKAGE is not Area::Own), a MOVE of marked bytes to LINKAGE/GLOBAL/EXTERNAL refused at the MOVE. Tests: options.rs ibm_rest_of_area_forgetting (rewritten), ibm_rest_of_area_moved_to_linkage; java USTRINGW/USTRINGR/USTRINGI/UUNSTRING/UTALLY/UREPLACE/UGLOBAL/UEXTERNAL/DSTRING/DINSPECT + group "undefined moved to linkage"; compile undefined-{string,inspect,global,linkage}-ibm. Stray options.rs.n, undefined.rs.new removed. IX217A/SQ224A still end (no STRING/UNSTRING/INSPECT/CALL in them).
- Round 4 6b133bd3c: a CALL in the caller forgot marks a called program carried into its own WORKING-STORAGE (kept between calls). Now only the first program of a run carries; any other which can return (USING, or a reachable End::Leave: GOBACK, EXIT PROGRAM, end of the procedure division; reachability taken widely from entry, ENTRYs, procedure starts, declaratives, SORT/ALTER targets) does not (undefined::can_return, not_first; applied in lower for id>0, in ir::join for later files, in Java translate for programs after the first). The first program carrying has no CALL, so no other program runs. Tests: options.rs ibm_rest_of_area_kept_between_calls, java group "undefined kept between calls", compile undefined-calls-ibm. Stray files: already deleted in ed8c6c403 (delete mode).
- Round 5 97ea1caf3: Java exempted program 0 from not_first, but gives main to any program nobody calls (ksub.cbl kmain.cbl starts at KMAIN). World::starts now decides both main (Translator::is_called) and the exemption; every called program, 0 included, gets not_first. Java test group with the called program first, started at Kmain (common::check_group_started_by); verified it fails with the old exemption ("MOVED\nFAILED" vs run "FAILED"). Empty stray cics.new files (llvm, native) deleted. Docs compatibility.md en/zh/ja (Java sub-bullet).
- Open: (1) Java follows carrying only in MOVE statements; for WRITE/REWRITE/RELEASE FROM and the like it checks the sender as used (stricter than run). (2) Java converts a group moved to a numeric item ('ABC   ' is not a number) where run moves bytes: Java gap independent of this task, its cross-check case left out. (3) Merge: T0129 adds a todo item on IX217A/SQ224A that this settles; delete it when merging.

## Notes for others
- PM: Java gap: a group MOVEd to a numeric item is converted in Java (fails "not a number") but moved as bytes by run (6.4 LR p. 405); worth a task. T0129 todo item on IX217A/SQ224A to delete at merge.

- 2026-12-22 03:35 pm: for merge-tester: when T0129 (61a329c23) and T0134 are in the same batch, delete T0129's todo.md item on IX217A/SQ224A (settled by T0134). Java gaps went to T0143.

- 2026-12-22 04:12 pm: review approved but doubt 1 is a regression (forgetting before ACCEPT/STRING/INSPECT/CALL wipes carried marks, undefined bytes reach DISPLAY): sent back to narrow it; doubt 2 MF ENVIRONMENT marks need a page or the old refusal. T0143 told to wait for the new sha.

- 2026-12-22 05:35 pm: re-review 03:22: STRING/UNSTRING/INSPECT and GOBACK into LINKAGE/EXTERNAL still leak; sent back with the conservative rule (check inputs; those receivers are unknown changes; carry only into own WS/LS). Stray files to remove.
- 2026-12-22 03:28 runtime-engineer: round 3 committed ed8c6c403. EC2: check --workspace --tests 0 warnings; interp/ir/runtime/native all ok; java files_and_calls 16/16; cli compile 7/7; manual_pages 2/2; NIST 16 programs plain 4/4, Java 16/16 same in GC/IBM/ISO1985, compiled 16/16 each; IX217A/SQ224A still ended for IBM (IBM.tsv unchanged). state review.
- 2026-12-22 03:46 runtime-engineer: round 4 committed 6b133bd3c (option b with the run's first program as the known main; option a would need every clear-all limited per program in three back ends). EC2: check 0 warnings; interp/ir/runtime/native all ok; java files_and_calls 16/16; cli compile 7/7; manual_pages 2/2; NIST 16 programs plain 4/4, Java 16/16 same x3, compiled 16/16 x3; IX217A/SQ224A still end (IBM.tsv unchanged). state review.
- 2026-12-22 PM: round-4 review (03:52): run/native fine; one Java leak: java/src/lib.rs:227 exempts lowered[0] but calls.rs:300-301 may give main() to another program (ksub.cbl kmain.cbl order). Fix next round: exempt only the program that gets main() (not world.is_called), apply not_first to every called program incl. 0; Java group with swapped order. Not dispatched: round wrap-up. T0143 must merge the fix afterwards.
- 2026-12-22 PM: next round also delete the empty stray files on main crates/cobaltite-llvm/src/emit/cics.new and crates/cobaltite-native/src/cics.new (from 1f350220d; found by the T0143 reviewer).
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 04:26 runtime-engineer: round 5 committed 97ea1caf3. EC2: check --workspace --tests 0 warnings; java files_and_calls 16/16 (new group fails with the old skip(1) exemption, checked); interp options 24/24; NIST 16 programs Java 16/16 the same in IBM/GC/ISO1985, plain 4/4; IX217A ended 6/0/0/0, SQ224A 3/0/0/0 in all three. target/tmp and target/release removed. state review.
- 2026-12-22 PM: round 5 97ea1caf3 checked against the 03:52 review: only the main() program exempt, all called programs incl. 0 get not_first; new swapped-order Java test shown to fail with the old exemption; stray cics.new deleted. ready-to-merge together with T0143 (merge both tips; java files_and_calls in the merge test). At merge delete T0129's todo item on IX217A/SQ224A.
