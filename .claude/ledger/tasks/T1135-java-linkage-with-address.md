---
id: T1135
title: Java - a called program whose LINKAGE record gets an address (SET ADDRESS OF, memory routines)
short: Java：被调用程序中的地址项
state: doing
priority: high
size: S
estimate_h: 4
actual_min: 26
owner: java-engineer
worktree:
branch:
depends: [T1009, T1017]
claims: []
progress: 25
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

## Time

- 2026-12-31 08:18 → 08:22 (4 min) task-investigator, loop 0 study
- 2026-12-31 08:23 → 08:41 (18 min) feasibility-checker, loop 0 study
- 2026-12-31 08:41 → 08:43 (2 min) task-investigator, study corrections after feasibility return
- 2026-12-31 13:21 → 13:23 (2 min) task-investigator, study corrections after 2nd feasibility pass

## Result
- Loop 0 study: `studies/T1135.md` corrected after the second feasibility pass: A2 — 12 of the 13 refused cases run after S1 alone (10 `call_cases` + `CALLS-1160-as-1122/-as-1124`); `calls-1160-as-1151` stays `java no` with the omitted-parameter refusal (`calls.rs:3722`, `HRLHLHPDF60L` general rule 1c; rows `CALLS-1047..1049`); CALLS-1160 expected text; notes on `Cobol.hasStorage`, condition data uses, header-RETURNING read side (`pointer_value(&Address::In(a))`) and `check_returned_is_there`. Cut unchanged: S1+S2 5-6 h M, no root task, S3 independent 1-2 h. Resubmitted to the gate; waiting for feasibility-checker pass.

## Notes for others
