---
id: T1135
title: Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines)
short: Java：被调用程序中的地址项
state: doing
priority: high
size: S
estimate_h: 4
actual_min: 214
owner: java-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1135
branch: t1135-2
sprint: 306
depends: [T1009, T1017]
claims: []
commits: [a0b8ef2b5]
progress: 95
updated: 2026-12-31 20:36
kind: code
phases: [study, design, code, unit]
---

## Brief

Java refuses every called program of Micro Focus with a LINKAGE record that gets an address (crates/cobaltite-java/src/lib.rs, 'each call of Micro Focus unlinks'), so the example HRLHLHEXAM04 does not run there. Run and compiled carry it out. Case table first; the rows on Java of design/cases/mf-library-memory.tsv (T1009) name the programs. Done: these programs run in Java as with run, or are refused with a reason; guide in three languages.

Study note (second feasibility pass, 2026-12-31): S1 alone runs 12 of the 13 refused cases (`CALLS-077, 079, 195, 196, 240, 279, 293, 294, 295, 296`, `CALLS-1160-as-1122/-as-1124`); `calls-1160-as-1151` stays refused in Java by the unrelated omitted-parameter refusal (`calls.rs:3722`, `HRLHLHPDF60L`, general rule 1c; rows `CALLS-1047..1049`), keep `java no` with those words. `MDR-089` stops after S1; `LKP-001`/`MLM-003` need S2; `mlm-055` runs after S1. Details studies/T1135.md §3/§5/§6/§8.5.

## Log

- 2026-12-31 08:18 study started: read refusals (cobaltite-java/src/lib.rs:626), ir/pointers.rs, interp/llvm tell_addresses, java calls.rs/pointers.rs/places.rs; ran lkp-001, MLM-001/003/055, sticky example, keep.cbl with run/compile/java; found second Java gap: the special register ADDRESS OF X as RETURNING/GIVING target (and as BY REFERENCE argument) fails in places.rs path.
- 2026-12-31 08:28 studies/T1135.md written (78 lines); gate: `python3 -I gate.py submit T1135 study task-investigator ...` → T1135 study submit (returns of study: 0). Cut S1+S2 = 5-6 h; S3 separate 1-2 h. Waiting for feasibility-checker.
- 2026-12-31 08:22 PM decisions applied to studies/T1135.md: T1135 = S1+S2 (5-6 h, M); S3 own task later (1-2 h); no-address message names the item as run (three_ways/messages.tsv:13 check); three_ways rows note; new rows CALLS 1811-1824, LKP 205-208, MLM 180-184, MDR 643-644 registered in row-ids.md; duplicate retry line removed from gates.tsv; study resubmitted.

- 2026-12-31 08:41 feasibility-checker: study RETURNED; Checked in studies/T1135.md: A1/A3/A4/A5/A6/A8 proved, A7 partly, A2 open (trial of 13 cases queued behind 3 pool runs on i-07b1 and stopped; calls-240/279 by reading); S2 site list misses header-RETURNING form (hdrret.cbl run WXYZ, Java ADDRESS OF A at calls.rs:2996 via give_returning); §5 misses SHS-058/059/060 MF messages, overlapping-operands.md, option-effects.md, translation/java.md; unlink in callee run()+enterAt(k); MLM-079/131/132 and calls_back feasible; cut 5-6 h M holds; selfcheck/T1135-points.md P1-P13.

- 2026-12-31 08:42 feasibility return addressed in studies/T1135.md (95 lines): S2 site list adds header-RETURNING path give_returning/value_for/take_back and :2354 pointTo (not assigned); unlink in callee run()+enterAt(k) (objects.rs:318-330, unit.rs:109, interp lib.rs:1454), first program too; §5 adds SHS-058/059/060 MF, overlapping-operands:181, option-effects:805, translation/java:1071-1094, MLM-079 retire, MLM-131/132 sticky, calls_back row+guide, messages.tsv:13 stays; A7 partly; A2 stays design risk (i-07b1 still busy with 305 precheck main, load 51, trial not run). Resubmitted at gate.

- 2026-12-31 13:18 feasibility-checker (2nd pass): trial build on t1135 (lib.rs:626 refusal filter false, reverted; pool i-0093) ran the 13 S1 cases + mdr-089 + lkp-001 + mlm-055/003: 12 of 13 run exit 0 (10 call_cases + calls-1160-as-1122/1124), mdr-089 runs to end without S1 (will stop after S1), lkp-001/mlm-003 hit ADDRESS OF CALL-AREA (S2), mlm-055 runs; calls-1160-as-1151 STILL refused by unrelated omitted-parameter pass-on (calls.rs:3722, HRLHLHPDF60L; rows CALLS-1047..1049) -> A2 refuted as 13, corrected to 12; study §5/§8.5/call-1160 row need the correction. Second Checked section appended to studies/T1135.md. RETURN.
- 2026-12-31 13:22 task-investigator: applied second-pass corrections to studies/T1135.md: §3/§5 13→12 after S1, CALLS-1160-as-1151 stays java no (calls.rs:3722 words), CALLS-1160 row expected text; §6 A1/A2/A7 notes (Cobol.hasStorage exists but names nowhere/gone; condition data uses need the check, IR checks.rs:150,529/undefined::condition_uses exclude Address::Of; header-RETURNING read pointer_value(&Address::In(a))→area.address() pointers.rs:331-334, write area.pointTo; check_returned_is_there harmless based_part None for item None pointers.rs:495); §7/§8.5 A2 resolved; cut unchanged (S1+S2 5-6 h M, no root task, S3 independent).

- 2026-12-31 13:22 feasibility-checker (3rd pass): study resubmitted (110 lines) with A2 corrected to 12 of 13, calls-1160-as-1151 kept `java no` (omitted-parameter refusal calls.rs:3722, HRLHLHPDF60L; rows CALLS-1047..1049), CALLS-1160 expected text, hasStorage/condition/header-RETURNING notes and not_yet.tsv:107 (verified: `java passing on OMITTED`). All corrections match the trial and reading; no open item. PASS at gate; points P1-P13 remain in selfcheck/T1135-points.md.
- 2026-12-31 13:26 internal-designer: design started; base merged origin/main 36deb7891 (t1135 had d1f24ca23; fast-forward to 36deb7891). Wrote selfcheck/T1135-matrix.tsv (297 combinations) first; tried rows with existing binary in /tmp/t1135-design/rows (keep/sticky1/sticky2/param/sticky2/cancel/initial/callback/retnull/hdrret/hdrretnull/hdrret2/ptrret/cond/mlm180/routine; log selfcheck/T1135-logs/run-trials.log and rule-against-rows.log). Found: run refuses recursion with Based (called_again_with_pointers), so no recursion row; 9 openesql SQLDA cases also carry the unlink refusal (osd-029-*, osd-031-*; study missed); SHS-058/059/060 are status-0 java yes and stay so (lazy checkAddress hook), not java refused.
- 2026-12-31 13:58 internal-designer: local-run rules (cobaltite-rules all tests incl design_cases) FAILED on design/calls.md backticked path:line; fixed paths, reran `tools/dev/local-run.sh /home/demo/Workspaces/koopa-rs-t1135 rules` -> all tests pass (design_cases ok); follow-up commit added.
- 2026-12-31 13:55 internal-designer: design/calls.md section "A record of LINKAGE which gets an address, in Java" (unlink in run()/enterAt(k), checked area subclass checkAddress/hasStorage hook, S2 based_at in system-area and header-RETURNING routes); related design pages updated; design/cases rows updated on t1135: calls.tsv (12 java yes, CALLS-1160 text, new CALLS-1811..1824), mf-library-memory.tsv (MLM-002/003/055 java yes, MLM-079 retired, MLM-131/132/166, new MLM-180/181), mf-directives.tsv (MDR-089, new MDR-643/644), mf-linkage-parts.tsv (LKP-001, new LKP-205), openesql-sqlda.tsv (OSD-029/031 text); selfcheck/T1135-design.tsv written, gate.py proof whole. Committed on t1135 (design files only).
- 2026-12-31 14:35 internal-designer: design return round 1 (gates.tsv 14:14) 8 points fixed: (1) openesql 9 cases measured on 36deb7891/91d8735b5 with only lib.rs:626-627 off and cases java yes: pool trial `openesql_sqlda order_of_bytes_behind_an_sqlda` ok, 9 of 400 cases, equal run/compiled/Java (`selfcheck/T1135-logs/openesql-trial.log`) — rows OSD-029/031 java yes valid; (2) CALLS-1817 is called program S via entryCallback, first-program callback refused by run called_again/called_again_with_pointers; (3) CALLS-1815/1816/MDR-643 flag-argument program (Y sets L, N displays); (4) scope: unlink only non-parameter LINKAGE MF; named check all MF based_records incl sticky/BASED outside LINKAGE, LKP-206 added; (5) matrix rewritten (63 lines): sticky java runs today, IBM/GC not refused, compiled honest, no placeholders, P64/ENTRY USING/INVOKE rows, check/lint/graph; (6) proof corrected (pointers.rs:23, docs overlapping-operands:157 already right, java-calls refused list no entry, trial lines); (7) codable: area ctors package-private, view/declare_view base class, Address::In(a.clone()), give_returning is_same_pointer guard, full storage()/root() caller list incl areaIfFound, b.records area filter; (8) MDR-089 no differences.tsv, expected cells split, LKP-206/207 added. design_cases/docs tests pass (`selfcheck/T1135-logs/design-docs.log`), gate proof whole; commit 84adcde73 on t1135.
- 2026-12-31 14:44 internal-designer: return round 2 (gates.tsv 14:36? two points) fixed: (1) guide tested example: docs/using/library-routines.md Memory section adds MEMCALL/MEMSUB called-program example (set ADDRESS OF LINKAGE mem-area, GOBACK RETURNING pointer, caller RETURNING ADDRESS OF work-area) in en/zh/ja with output block Hello! (row LKP-208); tests library_routines.rs::examples_of_the_guide_on_library_routines (run + compiled) and library_routines_java.rs::examples_of_the_guide_in_java updated to run it; old wording claiming single-first-program MEMORY block was called-program corrected; (2) INVOKE RETURNING ADDRESS OF identifier-10 in HRLHLHPDF90D/HRLHLHPDF922IMG but IR objects.rs:1345 accepts identifier only: trial invokeaddr.cbl exit 1 'not supported: invoke k "m" returning address of lg'; run/compiled/Java all refuse at lowering, does not apply, no row; proof cause line added; docs tests 5+3+3 pass, proof whole; commit e237f7d19.

## Time

- 2026-12-31 08:18 → 08:22 (4 min) task-investigator, loop 0 study
- 2026-12-31 08:23 → 08:41 (18 min) feasibility-checker, loop 0 study
- 2026-12-31 08:41 → 08:43 (2 min) task-investigator, study corrections after feasibility return
- 2026-12-31 13:21 → 13:23 (2 min) task-investigator, study corrections after 2nd feasibility pass
- 2026-12-31 13:26 → 13:55 internal-designer (29 min) loop 1 design
- 2026-12-31 14:14 → 14:35 internal-designer (21 min) loop 1 design corrections after return
- 2026-12-31 14:36 → 14:44 internal-designer (9 min) loop 1 design corrections after return round 2
- 2026-12-31 14:46 → 14:55 java-engineer (code, 9 min)
- 2026-12-31 18:05 → 20:05 java-engineer (code, 120 min)
- 2026-12-31 20:24 → (open) java-engineer (return round 1)
- 2026-12-31 14:52 java-engineer: code loop started; merged origin/next 7644d00be into t1135 (conflicts in calls.tsv, mf-directives.tsv, docs/evidence/README.md resolved as union; merge commit 0060b14b2). Base 7644d00be.
- 2026-12-31 18:11 java-engineer: resumed after delivery 306; design on main as ONE commit d0fbb9312d in branch t1135-2 (worktree switched to it, old branch t1135 kept; merge base 36deb7891, conflicts calls.tsv/mf-directives.tsv resolved as union; local-run rules 431/431). next not used any more. Code started (gate: design pass 14:45).
- 2026-12-31 18:33 java-engineer: S1+S2 written and committed in t1135-2; targeted pool runs green (call/address/linkage/directive/memory/openesql 9/guide/unit cases, Java included); local docs and rules tests pass; precheck running (first run: names::AREA lacked checkAddress, fixed and amended).
- 2026-12-31 20:05 java-engineer: code done; one commit a0b8ef2b5 on main (cfbcded96) in t1135-2, only T1135 files; precheck ok (rules 46, cli 60, java lib 10); directive/openesql/Java crate tables green (selfcheck/T1135-logs/suites.log); three_ways over the changed case files 2134 programs, 0 differ; submitted to the code gate.
- 2026-12-31 20:24 java-engineer: code returned (gates 20:18, P14-P17); design words for 2-4 first, then code; join with t1140-2 in t1135-2.
- 2026-12-31 20:36 java-engineer: round-1 points and T1140 join coded (t1135-2 4799298a21: a2a67ebdd3 T1135 reworded trailer + merge of t1140-2 402d5aaa53); return cases green in pool except where listed; T1325 taken in (filter in pointers.rs forgetting); method with a redefining parameter refused; precheck running.

## Result
- Code (Loop 2): commit a0b8ef2b5 (branch t1135-2, one commit on main). S1 unlink in run()/enterAt; MF checked Cobol.Area subclass naming the record (names::AREA has checkAddress); S2 address_given for system area and take_back, give_returning branch for header RETURNING; refusal removed. Cases CALLS-1811..1824, LKP-205..207, MDR-643/644, MLM-180/181 written; further programs of CALLS-1812/1813/1823/1824 are in address_cases.txt. MLM-003 case renamed its program to M (Java harness starts M).
- Deviations from the design: none in behaviour; rows CALLS-1812/1813/1823/1824 now also name address_cases.
- Affected: Java only. Called programs of Micro Focus with a LINKAGE record that gets an address, and RETURNING/GIVING ADDRESS OF, were refused and now run; a use of a record without an address now says `X is used, but it has no address` instead of `a record is used, but it has no address`. docs/using/calls.md (en, zh, ja), table of earlier Java behaviour.
- Open: three_ways and golden full not run whole (batch).
- Loop 0 study: `studies/T1135.md` corrected after the second feasibility pass: A2 — 12 of the 13 refused cases run after S1 alone (10 `call_cases` + `CALLS-1160-as-1122/-as-1124`); `calls-1160-as-1151` stays `java no` with the omitted-parameter refusal (`calls.rs:3722`, `HRLHLHPDF60L` general rule 1c; rows `CALLS-1047..1049`); CALLS-1160 expected text; notes on `Cobol.hasStorage`, condition data uses, header-RETURNING read side (`pointer_value(&Address::In(a))`) and `check_returned_is_there`. Cut unchanged: S1+S2 5-6 h M, no root task, S3 independent 1-2 h. Resubmitted to the gate; waiting for feasibility-checker pass.
- Loop 1 design: design/calls.md "A record of LINKAGE which gets an address, in Java" (S1 unlink in callee run()/enterAt(k) for Based{unlinked}; MF-only checked Cobol.Area subclass with checkAddress hook + hasStorage named message, lazy at byte access and never for ADDRESS OF/SET ADDRESS OF; S2 based_at register target in system-area arm and header-RETURNING give_returning/take_back with area.address()/area.pointTo, value_for unchanged for S3). Rows added CALLS-1811..1824, LKP-205, MLM-180/181, MDR-643/644; MLM-079 retired; 12 call/address cases + MDR-089 + MLM-003/055 + LKP-001 + 9 openesql SQLDA cases (OSD-029/031) to run; calls-1160-as-1151 stays java no with omitted-parameter words. Matrix selfcheck/T1135-matrix.tsv (297 combinations), logs selfcheck/T1135-logs/run-trials.log, rule-against-rows.log, proof selfcheck/T1135-design.tsv (gate.py proof: whole); `tools/dev/local-run.sh /home/demo/Workspaces/koopa-rs-t1135 rules` passes all cobaltite-rules tests including design_cases (second commit 91d8735b5 fixed path:line in design/calls.md). Note for design review: P5 study assumption "all 13 run" was resolved by study trial (12 run; calls-1151 refused); openesql 9 cases need the code loop to run openesql_sqlda.rs in Java and report any remaining SQLDA difference.
- Loop 1 design corrections (round 1): commit 84adcde73 (after 8bb984189, 91d8735b5); design/calls.md corrected scope/unlink, P8 callback, codable constructor/view/caller details, openesql trial equal on 36deb7891 (9 of 400 cases ok), MDR-089 no differences; rows CALLS-1815/1816/1817/1820/1824, MDR-643/644, LKP-205/206/207, MLM-180/181; matrix 63 lines; proof selfcheck/T1135-design.tsv whole; `tools/dev/local-run.sh t1135 docs` passes 5+3+3 (`selfcheck/T1135-logs/design-docs.log`).
- Loop 1 design corrections round 2: commit e237f7d19; design/calls.md guide tested MEMCALL/MEMSUB example (LKP-208) and INVOKE RETURNING ADDRESS OF answered (objects.rs:1345; trial invokeaddr.cbl exit 1); matrix 63 lines updated; proof selfcheck/T1135-design.tsv whole (with cause line); `local-run.sh t1135 docs` 5+3+3 pass (selfcheck/T1135-logs/design-docs.log).

## Notes for others

- 2026-12-31 20:05 java-engineer: I set `state: running` when resuming (was blocked); the state is the PM's to set, now ready for review.

- Resubmitted design after return round 1; openesql 9 cases measured equal in pool trial on 36deb7891 with only the refusal off, so no finding needed. Code loop: implement S1+S2 per design/calls.md; docs en/zh/ja per Files/Guide bullets; rows and case files per list.
- 2026-12-31 15:47 pm: blocked: code paused on purpose: carry-over of 303/304 has the machines first (user). Goes on when delivery 306 is pushed, on main, not on next; the changes so far are in its worktree.
