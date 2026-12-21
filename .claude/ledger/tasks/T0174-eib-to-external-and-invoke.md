---
id: T0174
title: "CICS: EIB (or a part) passed to a routine outside the run or to an INVOKEd method is not checked"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 38
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0174-eib-external
branch: t0174-eib-external
started: 2026-12-22 06:44
finished: 2026-12-22 07:04
depends: [T0171]
claims: [crates/cobaltite-interp/src/cics.rs eib_arguments, crates/cobaltite-native cbl_eib_arguments, crates/cobaltite-ir/src/cics.rs]
evidence: [APR SC34-7402-00 pp. 38-39]
commits: [1b119d426, 10577fa05]
updated: 2026-12-22 08:24
---

## Brief

From the T0171 re-review (tasks/T0171-eib-single-field-call-arg.md Log 06:18): CALL of a routine outside the run (library/system routine, a program not loaded by Cobaltite) and INVOKE of a method pass EIB bytes without any check of what is read. Reads there cannot be told: require every EIB field (like `None` in eib_parameters) or refuse, in interp and native, with tests citing APR pp. 38-39 and a compile test; cics.md en/zh/ja. Start after T0171 is merged.

## Time
- 2026-12-22 06:44 → 07:04 runtime-engineer (20 min)
- 2026-12-22 07:08 → 07:15 runtime-engineer (12 min)
- 2026-12-22 08:18 → 08:24 runtime-engineer (6 min)

## Log
- 2026-12-22 06:44 runtime-engineer: started in worktree koopa-rs-t0174-eib-external on c6207c2c0; read T0171 Result.
- 2026-12-22 06:56 runtime-engineer: code: description eib::outside (all fields needed, names first unknown field, cites APR pp. 38-39); interp Machine::eib_outside (shared into_eib with eib_arguments) called where a routine outside the run is really called (unit test, DL/I, SQLLIB, described Returns) and before INVOKE by name; native cbl_eib_outside + llvm Gen::eib_outside in the same places (dli/sql/unit/described yes-branches, invoke). Name that is nothing (missing) and BY CONTENT/VALUE unaffected; INVOKE USING DFHEIBLK already refused statically (whole_eib). Tests: interp cics_options eib_passed_outside_the_run_apr_pages_38_39; compile cics-eib-outside-mf, cics-eib-invoke-mf; docs cics.md en/zh/ja. Outside claims (no active task claims them): interp testing.rs/dli.rs/sql.rs/described.rs/objects.rs, description eib.rs, llvm emit.rs/emit/{cics,dli,sql,unit}.rs, cli tests/compile/*, docs cics.md. progress 60 (code+tests+docs written; EC2 run and commit left)

- 2026-12-22 07:02 runtime-engineer: EC2: check --workspace --tests 0 warnings; interp cics 59, cics_options 12, dli 14 passed; cli compile 7 passed (native ran, no Skipped; run output of both new programs shows the refusal after the lines before it); message tweak ("is not known here") then rerun check 0 warnings, cics_options 12, compile 7, manual_pages 2. No IR lowering change, so no golden/NIST.
- 2026-12-22 07:04 runtime-engineer: commit 1b119d426 in t0174-eib-external; ec2.md line removed; progress 100 (brief steps: interp, native, tests, compile test, docs, commit)

- 2026-12-22 07:07 reviewer: review of 1b119d426 (read-only, ~3 min): FIX. (1) interp/native disagree on LINK/XCTL of a described program with COMMAREA in the EIB (COMMAREA(EIBTRNID), or MY-EIB after ADDRESS EIB): interp program_for -> call_described -> eib_outside refuses, worded "CALL of X"; native described_link (cobaltite-native/src/cics.rs:367) has no check and goes on. Decide, make both equal, fix wording, test. (2) gap: an address of the EIB passed as a value is not caught: P from ADDRESS EIB(P) passed BY REFERENCE or BY VALUE, BY VALUE ADDRESS OF EIBTRNID / ADDRESS OF MY-EIB (whole_eib covers only DFHEIBLK). (3) tests: SQLLIB and unit-test paths untested (placement differs: sql before the count check, unit before with_length/unit_test); native covers only described+INVOKE (no DL/I, no passed-on parameter). Doubt for PM: a described stand-in for the APG pattern CALL 'SUB' USING DFHEIBLK DFHCOMMAREA is now always refused (NOT_KNOWN), though its effect is fixed by the description. OK: "holds EIB bytes" = argument start in [eib, eib+85) at run time, so COMMAREA, WS copies, BY CONTENT temporaries are not caught; in-run CALL still goes through eib_arguments; PCB/SQLCA arguments unaffected; docs en/zh/ja agree, CJK spacing fine.

- 2026-12-22 07:15 runtime-engineer: fix round (uncommitted in worktree): decision applied, described routines need no EIB field (interp described.rs and llvm described() no longer call eib_outside; LINK/XCTL go the same way, native described_link unchanged); ir whole_eib also refuses ADDRESS OF an EIB field; interp test rewritten (DL/I for the refused cases incl. literal/item/passed-on, SQLLIB via PRO_COBOL thread_local, unit routine, static refusals for ADDRESS OF EIBTRNID BY VALUE/REFERENCE, pointer from ADDRESS EIB BY REFERENCE/VALUE, BY VALUE ADDRESS OF MY-EIB) + new eib_to_a_described_routine_apr_pages_38_39 (CALL SUB USING DFHEIBLK DFHCOMMAREA, LINK/XCTL COMMAREA(EIBTRNID|MY-EIB)); compile tests cics-eib-outside-mf (reworked: described CALL+LINK go on, DL/I by item refused), cics-eib-on-mf, cics-eib-unit-mf, cics-eib-sqllib-mf (--sql oracle), cics-eib-xctl-mf; cics.md en/zh/ja. Not yet built or run.
- 2026-12-22 07:15 runtime-engineer: BLOCKED: EC2 box shutting down at 07:13 ('System is going down', ssh closed; status still 'running'); nothing ran. Not restarted (start needs approval). Remaining: run check, interp cics/cics_options/dli, cli compile; fix what fails (expected outputs of XCTL to a described program and SQLLIB under MF not yet verified); commit. Remaining estimate 0.3-0.5 h.

- 2026-12-22 08:24 runtime-engineer: EC2 (new box): check 0 warnings; interp cics 59, dli 14, cics_options first 12/13: LINK COMMAREA(MY-EIB) failed with 'P uses EIBTIME' (the linking program reads a record over the EIB used as COMMAREA, its own static use, unchanged); test now LINK/XCTL COMMAREA(EIBTRNID) and pins the MY-EIB case as that error; compile xctl-mf likewise. Rerun: check 0 warnings, cics_options 13, cli compile 7 (no Skipped); run outputs: outside (described CALL and LINK go on, CBLTDLI by item refused), on (passed-on to CBLTDLI refused), unit, sqllib (MF --sql oracle + CICS works) refused, xctl 'linked' then ends. Commit 10577fa05; targets cleaned; ec2.md line removed. progress 100

- 2026-12-22 08:29 reviewer: re-review of 10577fa05 (read-only, ~5 min): PASS. 07:07 list: (1) LINK/XCTL to a described program: eib_outside removed from interp call_described and llvm described yes-branch, native described_link never had it, so both agree; pinned by eib_to_a_described_routine and compile cics-eib-xctl-mf/outside-mf. (2) ADDRESS OF an EIB field refused statically in whole_eib; pointers from ADDRESS EIB and ADDRESS OF a record over the EIB refused by eib_overlays, BY REFERENCE and BY VALUE, pinned. (3) SQLLIB, unit test, DL/I native and passed-on paths now tested (interp and compile). Description engine: Call = program/repeats/does; Does::Returns sets only constant Values (Text/Number/Bytes); Calls::next picks by order, never by argument contents; give() reads back only what it wrote; so "needs no field" is not a leak. Doubt only (no fix needed now): a description can set an item inside the EIB (sets EIBTRNID with CALL 'SUB' USING DFHEIBLK); it is a write, not a read. docs en/zh/ja agree.

## Result
Fix round 10577fa05 (review 07:07 + PM decision): described routines need no EIB field (CALL, LINK, XCTL; interp and native agree); DL/I, SQLLIB, unit test, INVOKE still all fields; ir whole_eib refuses ADDRESS OF an EIB field; pointer from ADDRESS EIB and ADDRESS OF a record over the EIB as values were already refused (eib_overlays), now pinned. Tests: interp cics_options eib_passed_outside_the_run_apr_pages_38_39 (rewritten), eib_to_a_described_routine_apr_pages_38_39; compile cics-eib-outside-mf (reworked), -on-, -unit-, -sqllib-, -xctl-mf. EC2: check 0 warnings, interp cics 59, cics_options 13, dli 14, cli compile 7 no Skipped. No golden/NIST (per PM note). Docs cics.md en/zh/ja.

Commit 1b119d426 (branch t0174-eib-external, on c6207c2c0).

- The EIB, a field or any part of it passed BY REFERENCE by CALL to a routine outside the run (described Returns, DL/I CBLTDLI/AIBTDLI, SQLLIB, unit test routines; literal or item name; a parameter that has the EIB passed on) or by INVOKE (MF, before the method is looked for) needs all EIB fields: `eib::outside` (cobaltite-description) names the first unknown field and cites APR SC34-7402-00 pp. 38-39. As NOT_KNOWN (APPC fields such as EIBATT) are never known, in practice this always refuses.
- Interp `Machine::eib_outside` (shares `into_eib` with `eib_arguments`), called only where the routine is really called; native `cbl_eib_outside` emitted by llvm `Gen::eib_outside` in the same branches (dli/sql/unit/described yes-branches, invoke after the name).
- Unaffected: a name that is nothing (`missing = true`, ON EXCEPTION), BY CONTENT/BY VALUE (copies; caller use checked as its own), runs without CICS. INVOKE USING DFHEIBLK and CALL BY CONTENT DFHEIBLK stay refused before the run (`whole_eib`), pinned in the test.
- Tests: interp cics_options `eib_passed_outside_the_run_apr_pages_38_39` (whole, field, BY REFERENCE EIBCALEN, DFHEIBLK(9:4), (10:3), ADDRESS-EIB record and part, literal and item name, passed-on parameter, CBLTDLI, BY CONTENT/VALUE, missing name, non-CICS, INVOKE, static refusals); compile `cics-eib-outside-mf`, `cics-eib-invoke-mf`. EC2 numbers in Log. Not run: golden, NIST (no IR lowering change), Java.
- Not tested one by one: the SQLLIB and unit-test routine paths (same helper, one call line each).
- Docs: cics.md en/zh/ja (new "Refused when it runs" bullet, Tests line). No compatibility table change (no row covers this).
- Outside claims (no running/review task claims them): interp testing.rs/dli.rs/sql.rs/described.rs/objects.rs, description eib.rs, llvm emit.rs and emit/{cics,dli,sql,unit}.rs, cli tests/compile/*, docs cics.md.

## Notes for others
- 2026-12-22 PM: blocked: waiting for EC2 (user: not now). Fix round written, uncommitted; to run: check, interp cics/cics_options/dli, cli --test compile.
