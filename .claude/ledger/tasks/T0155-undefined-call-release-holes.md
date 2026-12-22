---
id: T0155
title: "IBM rest of area: undefined bytes passed by CALL USING, unchecked after CALL, RELEASE FROM (holes since T0110)"
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 39
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0155-ibm-area-holes
branch: t0155-ibm-area-holes
depends: [T0134]
claims: [crates/cobaltite-ir/src/undefined.rs, interp/native/java undefined checks at CALL and RELEASE]
evidence: [T0134 review Log 03:31 (tasks/T0134-undefined-marks-follow-move.md); Enterprise COBOL 6.4 LR p.426/429 (rest of area undefined); user decision 2026-12-22: keep refusing]
commits: [baeab313a, 3bd1e4c7a]
updated: 2026-12-22
---
## Brief

Holes found in the T0134 review, there since T0110: (1) CALL USING R passes undefined bytes of a short record to the called program without a check; (2) after any CALL a later DISPLAY R is not checked (the CALL forgets all marks); (3) likely RELEASE SR FROM R in Java and native: the implied MOVE sits at a statement whose checks are skipped. Close each so undefined bytes are refused where used (a BY REFERENCE/CONTENT/VALUE argument with marks is refused at the CALL unless the callee is known to carry marks), in interpreter, native and Java; tests for each; IX217A/SQ224A and the 16 NIST programs unchanged. Branch from T0134's final tip.

## Time

- 2026-12-22 09:44 → 10:09 runtime-engineer (25 min)
- 2026-12-22 10:12 → 10:26 runtime-engineer (14 min, round 2)
- 2026-12-22 10:09 → 10:16 reviewer (7 min, review, not in actual_min)
- 2026-12-22 10:25 → 10:28 reviewer (3 min, re-review, not in actual_min)

## Log

- 2026-12-22 09:44 runtime-engineer: start; read undefined.rs and CALL/RELEASE checks in interp, LLVM, Java
- 2026-12-22 09:58 runtime-engineer: code: ir undefined::call_uses (CALL arguments checked; 6.4 LR "CALL statement" pp.320/321), call_forgotten (only BY REFERENCE args + RETURNING item forgotten; all when watched overlaps global_storage, which now also holds records whose address is taken); Release is followed and uses its record (RELEASE FROM p.430); interp/LLVM: followed operations of a forgetting statement are checked (BY CONTENT copies, implied MOVE of RELEASE FROM), CALL end checks args then forgets selectively; Java the same per statement. Tests: interp options.rs ibm_rest_of_area_passed_by_call, ibm_rest_of_area_released; java files_and_calls undefined_passed_and_released; compile undefined-{passed,after-call,released}-ibm. Docs compatibility en/zh/ja. progress 60
- 2026-12-22 10:05 runtime-engineer: EC2: check --workspace --tests 0 warnings; runtime lib 112/112; interp all binaries ok (options 26/26); java files_and_calls 17/17, keyed_and_sorted 16/16; cli compile 7/7. progress 75 (NIST subset running)
- 2026-12-22 10:08 runtime-engineer: NIST IX217A SQ224A + the 14 others of T0134 + all IC and ST (79 programs) plain/Java (78 same, 1 refused, 0 different x3 dialects)/compiled 79 x3: tables unchanged, tests ok; manual_pages 2/2; run output of the 3 new compile programs checked (refusal at CALL line 25, after CALL at DISPLAY R line 29, at RELEASE FROM R line 37). Commit baeab313a. progress 100 (all three holes closed in three back ends, tests, docs)
- 2026-12-22 10:30 runtime-engineer: round 2 (PM 10:14 + review 10:16): a statement which forgets all now forgets only the current program's own watched storage (undefined::own_watched; interp forget_own, LLVM forget_own via cbl_defines, cbl_forget removed; Java marks carry their owner program, Cobol.forget(owner)); this also makes untracked callees forget nothing at Invoke/Cics/Dli/StopSort ends in interp, as LLVM/Java (review 2); forgotten(Point{to}) = Some(to) (review 1); call_forgotten never forgets all (refuse side: GLOBAL/EXTERNAL/addressed records keep marks), global_storage also has records of a GLOBAL FD (review 3); Java forgetting branch uses used() like interp. Tests: options.rs ibm_rest_of_area_passed_with_addresses (BY CONTENT ADDRESS OF, OMITTED, address taken, GLOBAL FD), ibm_rest_of_area_kept_by_callee (STRING callee, SORT callee); java UPASSB + groups kept by callee (STRING, SORT); compile undefined-callee-ibm, undefined-callee-sort-ibm. Docs compatibility/native en/zh/ja, todo.md over-strict item. progress 80 (EC2 run pending)
- 2026-12-22 10:26 runtime-engineer: EC2: check 0 warnings; runtime 112, native, interp/ir all ok (options 28/28 after dropping an ADDRESS OF file-record case: refused by lowering, "there is no ADDRESS OF R, as it is in the FILE SECTION", so a file record cannot be addressed); java files_and_calls 17/17, keyed_and_sorted 16/16; cli compile 7/7 no Skipped; manual_pages 2/2; NIST 79 (16 named + IC + ST) plain/Java (78 same, 1 refused, 0 different x3)/compiled unchanged. Commit 3bd1e4c7a. progress 100
- 2026-12-22 10:16 reviewer: review baeab313a changes requested. Confirmed: (a) CALL with BY VALUE pointer, or BY VALUE/BY CONTENT ADDRESS OF, lowers Operation::Point (ir pointers.rs:461) at the CALL statement; Point is not followed and undefined::forgotten gives None (undefined.rs:339-344), so interp (files.rs:419), LLVM (emit/undefined.rs:104) and Java (forgets_all) forget all marks before call_uses: after a short READ, `CALL 'SUB' USING BY VALUE P, BY REFERENCE R` passes R unchecked and a later DISPLAY R is accepted; fix: forgotten(Point{to}) = Some(to), test. (b) interp next() (lib.rs:1083) clears all marks at a non-followed end (Invoke/Cics/Dli/XmlEvent/StopSort) also in a callee which tracks nothing, while LLVM (emit/undefined.rs:80 `if !tracks return`) and Java emit nothing there: caller READ short; CALL 'SUB'; SUB does SORT ... INPUT PROCEDURE (or INVOKE) and GOBACK; caller DISPLAY R prints in run, refused compiled/Java (new now that CALL keeps marks); fix: gate by has_tracked of the current program, test. (c) lower.rs:641 global_storage uses items[i].global, false for records of a GLOBAL FD (semantics build.rs:1518 takes only the record's own clause; lib.rs:618 checks file.global separately): a nested program writing such a record keeps the caller's marks (wrong refusal), docs say GLOBAL is covered. (d) no test for the new forget-all path (GLOBAL/EXTERNAL/address-taken record, lower.rs change), BY VALUE, OMITTED, RETURNING; Java group lacks the BY CONTENT R(1:3) + R(4:1) case. Doubts: Java forgetting statements check uses() not used() (stricter than interp for a followed MOVE to a shorter item there); the Open item "callee clear-all forgets caller marks" (leak in all three) is only in Result, not in docs/todo.md. RELEASE FROM correct in all three; docs en/zh/ja consistent, CJK spacing ok; no vendor comparison; no Cargo change.
- 2026-12-22 10:28 reviewer: re-review 3bd1e4c7a approve (all four 10:16 findings fixed and tested: Point forgets its pointer; untracked ends no longer forget in run; GLOBAL FD records in global_storage; tests for ADDRESS OF, OMITTED, GLOBAL file, callee STRING, callee SORT, Java BY CONTENT R(1:3)+R(4:1)). Leak hunt, no new leak: owner-scoping only forgets less (marks are made only by READ of own files and MOVE into own storage, and a program with CALL carries none, so marks live in static FD record areas; "own" = program storage, same for recursive invocations as WORKING-STORAGE/FD are shared); a callee's followed writes into caller GLOBAL/EXTERNAL/addressed data define in all three (interp store defines, native cbl_store/cbl_move_to define in any case, Java Area.put), unfollowed ones keep marks (refuse side, in todo.md); BY REFERENCE args checked at CALL then forgotten; CANCEL leaves stale marks (refuse side). Pre-existing, documented ("only the program's own items ... not items which point there"): a callee reading caller bytes via a pointer passed BY VALUE or a nested program reading a GLOBAL FD record is unchecked. RETURNING forgetting untested: not a leak (forgets one item which the callee's GOBACK fills), add a case when next touched; not blocking.

## Result

- Commit baeab313a on t0155-ibm-area-holes (from origin/main with T0134).
- (1) CALL arguments are checked before the call (undefined::call_uses; 6.4 LR "CALL statement" pp. 320/321): BY REFERENCE and BY CONTENT (the copy MOVE at the CALL statement is now checked too). No callee carries marks today (its LINKAGE is not watched), so passing undefined bytes is always refused.
- (2) After a CALL only the marks of BY REFERENCE arguments and the RETURNING item are forgotten (undefined::call_forgotten); all are forgotten when a watched record overlaps global_storage, which now also includes records whose address a statement takes (lower.rs). Programs with CALL still carry no marks.
- (3) RELEASE is followed and uses its record; the implied MOVE of RELEASE FROM is checked in interp, LLVM and Java (p. 430). The interpreter had the same hole (it runs SORT).
- Tests: options.rs ibm_rest_of_area_passed_by_call, ibm_rest_of_area_released; java files_and_calls undefined_passed_and_released (2 groups); compile undefined-passed-ibm, undefined-after-call-ibm, undefined-released-ibm.
- Docs: compatibility.md en/zh/ja (rest-of-area section).
- Round 2, commit 3bd1e4c7a: clear-all is scoped to the current program's own watched storage (undefined::own_watched; interp/LLVM forget_own, cbl_forget removed; Java marks carry an owner, Cobol.forget(owner)), so a callee's STRING no longer clears the caller's marks and an untracked callee forgets nothing at INVOKE/CICS/DLI/SORT ends in run either; forgotten(Point{to}) = Some(to); call_forgotten never forgets all (refuse side), global_storage includes GLOBAL FD records (for carrying); Java forgetting statements use used(). Tests options.rs ibm_rest_of_area_passed_with_addresses, ibm_rest_of_area_kept_by_callee; Java UPASSB + two callee groups; compile undefined-callee-ibm, undefined-callee-sort-ibm. Docs compatibility/native en/zh/ja; todo.md over-strict item.
- Open: over-strict cases in docs/todo.md (bytes a callee writes after its argument or into GLOBAL/EXTERNAL/addressed records keep their marks); RETURNING is forgotten by code but has no test; a file record cannot be addressed (lowering refuses ADDRESS OF a FILE SECTION item), so the addressed case is not testable with READ marks.

## Notes for others
