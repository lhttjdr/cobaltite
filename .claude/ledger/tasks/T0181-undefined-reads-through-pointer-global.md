---
id: T0181
title: "IBM rest of area: unchecked reads of marked bytes through a BY VALUE pointer in a callee and of a GLOBAL FD record in a nested program; RETURNING forget test"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 1
actual_min: 36
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0181-undefined-ptr-global
branch: t0181-undefined-ptr-global
depends: [T0155]
claims: [crates/cobaltite-ir/src/undefined.rs, interp/native/java undefined checks]
evidence: [tasks/T0155-undefined-call-release-holes.md Log 10:28 re-review: pre-existing, docs say only the program's own items are checked]
commits: [422666433, a3ca627e0, cb6a719bd (merge main), ffa00dabf]
updated: 2026-12-22
---

## Brief

Found in the T0155 re-review (pre-existing, not introduced): (1) a callee that receives a pointer BY VALUE and reads the caller's marked bytes through it is not checked; (2) a nested program reading a GLOBAL FD record of its parent is not checked. Both accept undefined bytes silently. Refuse such reads (or refuse the CALL/nesting pattern when marks exist) in interp, native and Java, with tests citing the IBM pages used in T0110/T0134/T0155; NIST tables unchanged. Also add the missing test for RETURNING forgetting.

## Time

- 2026-12-22 10:29 → 10:42 runtime-engineer (13 min)
- 2026-12-22 10:44 → 10:53 runtime-engineer (9 min, round 2)
- 2026-12-22 10:56 → 11:00 runtime-engineer (4 min, round 3, local)
- 2026-12-22 11:35 → 11:45 runtime-engineer (10 min, merge main, EC2 tests, commit)
- 2026-12-22 10:42 → 10:44 reviewer (2 min, review, not in actual_min)
- 2026-12-22 10:52 → 10:55 reviewer (3 min, re-review, not in actual_min)

## Log

- 2026-12-22 10:29 runtime-engineer: start; IBM 6.4 LR "ADDRESS OF" p.19: ADDRESS OF only of LINKAGE, LOCAL-STORAGE, WORKING-STORAGE items, so a pointer to a record area can only come from the address of a BY REFERENCE argument in the callee (reach up to the record end); lowering already refuses ADDRESS OF a FILE SECTION item
- 2026-12-22 10:41 runtime-engineer: undefined::call_uses(program, end) also uses the whole record area of a tracked file when a BY REFERENCE argument overlaps it (reach, also through its address) or when the record is in global_storage (GLOBAL FD, used unchecked by contained programs); interp/LLVM/Java (Java maps the file record place to record_area). Tests: options.rs ibm_rest_of_area_global_and_returning (nested GLOBAL FD refused at the CALL; RETURNING R2 forgets its marks, DISPLAY R gives ABCXYZ), passed_by_call/passed_with_addresses updated (R(1:3) BY REFERENCE now refused with "F is used"); compile undefined-nested-ibm, after-call program adjusted. Docs compatibility en/zh/ja. EC2: check 0 warnings; interp all (options 29/29); java files_and_calls 17/17, keyed_and_sorted 16/16; cli compile 7/7; manual_pages 2/2; NIST 79 (16 named + IC + ST) plain/Java (78 same, 1 refused, 0 different x3)/compiled unchanged. Commit 422666433. progress 100
- 2026-12-22 10:53 runtime-engineer: round 2 (review 10:44, PM option b): undefined::refused_call refuses a run before it starts when a program takes or sets the address of a LINKAGE item (Program::addresses_linkage from pointers::addressed) and a CALL passes an item of a tracked record BY REFERENCE (6.4 LR "ADDRESS OF" p.19, "READ statement notes"); run (Failure::Program), compile (refuse), Java (Err). Test options.rs ibm_rest_of_area_address_kept (refused with R, runs with W). No compile/Java test: compile refuses at compile time and Java at translation, which the cross-check runners do not compare. EC2: check 0 warnings; interp all, java files_and_calls/keyed_and_sorted/gnucobol, cli compile all ok; NIST 79 plain/Java/compiled unchanged, none newly refused. progress 100
- 2026-12-22 10:55 runtime-engineer: round 3 (re-review 10:55), local only, UNCOMMITTED and UNTESTED in the worktree: compile.rs addresses_kept_of_passed_records_are_not_supported (cobaltite compile refuses with 'not supported when compiling: not supported: R is passed BY REFERENCE ...'), java files_and_calls addresses_kept_of_passed_records_are_refused (translated_together errors start with 'not supported in Java: R is passed ...'; Java keeps its usual 'not supported in Java:' prefix, as its other refusal tests expect). To do next round: run both on EC2, then commit.
- 2026-12-22 11:45 runtime-engineer: merged origin/main 78c913241 (main 6b9ae43a3) as cb6a719bd, clean; EC2: check 0 warnings, cli compile 8/8 (no Skipped), java files_and_calls 18/18, interp options 30/30; commit ffa00dabf; state review
- 2026-12-22 10:44 reviewer: review 422666433 changes requested (one confirmed leak left in the claim). Verified: 6.4 LR p.19 (PDF 47) "ADDRESS OF ... a data item in the LINKAGE SECTION, the LOCAL-STORAGE SECTION, or the WORKING-STORAGE SECTION", so a pointer into a record area comes only from ADDRESS OF a callee's LINKAGE item bound to it; the whole-area check at a CALL with a BY REFERENCE part, the GLOBAL FD check, RETURNING test, interp/LLVM/Java equal (Java record_area mapping) are correct. Confirmed leak: that address outlives the CALL. Call 1 (record all defined): CALL 'SUB' USING R; SUB does SET P-SAVED TO ADDRESS OF K (its WS, or EXTERNAL, or returned BY REFERENCE/RETURNING to the caller). Then READ F short; call 2: CALL 'SUB' (no argument overlapping R, so no whole-area check) and SUB does SET ADDRESS OF K TO P-SAVED, DISPLAY K -> undefined bytes printed in run, compiled and Java; same when the caller gets the pointer back and reads R through its own LINKAGE item (LINKAGE is not watched). Quick fix: a tracked record passed BY REFERENCE by any CALL of the program counts as escaped when any program of the run takes ADDRESS OF a LINKAGE item (crate::pointers::addressed has it); then every CALL checks the whole area, and a use of a based/LINKAGE item in the program is checked against the marks by its run-time range (interp/native can check absolute ranges unfiltered by watched), or refuse that combination with its page. Sibling contained programs: not a practical leak, since contained programs never make marks (tracks needs file.outer None) and the parent's CALL to the first contained program already checks the GLOBAL record; only a RECURSIVE parent re-entered from a contained program can make marks while siblings run. Pre-existing, related, not in this brief: a contained program which itself READs the parent's GLOBAL file short makes no marks (tracks: file.outer is Some), nor does a short READ of an EXTERNAL file (record not in Own), so later uses of the rest are unchecked everywhere; quick fix: refuse such a READ under rest-of-area = undefined, or mark in the owner's area. Over-strictness (CALL USING R-FIELD refused after a short READ) accepted by PM; docs en/zh/ja ok.
- 2026-12-22 10:55 reviewer: re-review a3ca627e0: the pointer-escape leak is closed. A pointer into a record area needs ADDRESS OF a LINKAGE item bound to it (p.19), which needs the record passed BY REFERENCE; pointers::addressed also catches SET ADDRESS OF K TO P (addressOf node), BY REFERENCE ADDRESS OF and EXEC CICS ADDRESS OF, so saving in WS/EXTERNAL, giving it back, and the caller reading R through its own LINKAGE all need addresses_linkage and are refused before the run; a contained program passing a parent GLOBAL record is not seen by refused_call, but no contained program runs while marks exist (parent CALL checks the GLOBAL record; only a RECURSIVE parent re-entered differs). Changes requested only for tests: refused_call has new call sites in LLVM (emit.rs:499) and Java (lib.rs:298, own "not supported in Java" text) without tests; add a compile refusal program and a Java error case (testing.md: each refusal tested; cross-check rule). Follow-up, pre-existing: arguments of INVOKE ... USING and EXEC CICS LINK COMMAREA are neither checked at the call (call_uses only End::Call) nor seen by refused_call.

## Result

- Commit 422666433 on t0181-undefined-ptr-global (on 3bd1e4c7a).
- Conservative refusal at the CALL: passing any part of a record of a tracked file BY REFERENCE, or calling while a GLOBAL FD record has marks, checks the whole record area (message names the file record, "F is used"). Closes the callee reading through a pointer (only obtainable via the address of a BY REFERENCE argument, p.19) and the nested program reading a parent GLOBAL FD record. RETURNING forget test added.
- Round 2: runs combining ADDRESS OF a LINKAGE item with a tracked record passed BY REFERENCE are refused before they start (run, compile, Java).
- Round 3: merged origin/main (cb6a719bd, clean); ffa00dabf adds compile.rs `addresses_kept_of_passed_records_are_not_supported` and Java `addresses_kept_of_passed_records_are_refused`. EC2: check 0 warnings, cli compile 8/8, java files_and_calls 18/18, interp options 30/30.
- Over-strict by design: CALL USING R-FIELD after a short READ is refused even if the callee reads only its field. Open: a sibling contained program called by another contained program does not check the parent's GLOBAL records (only the caller's own files are checked); Java has no new group of its own for these two cases (covered by the existing UPASSP group and run/compiled tests).

## Notes for others
