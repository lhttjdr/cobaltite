---
id: T1232
title: "Java: a CALL uses the bytes of its arguments, and the rest of the record only as far as the program called reaches"
short: "Java：CALL 只用到的字节（IBM 短记录）"
state: doing
priority: high
size: S
estimate_h: 4.5
sprint: 306
depends: [T0048]
claims: []
progress: 15
actual_min: 17
updated: 2026-12-31 14:21
kind: code
phases: [study, design, code, unit]
---

## Brief

Split off T0048 slice 1: review 1, points 1 to 3 (selfcheck/T0048-review-1.md). Until then Java stops as today.
- 2026-12-30 pm: UKC-128 (undefined bytes shown in silence after ON EXCEPTION, Java) belongs here too.
- From T1125: Java still takes marks before CALL (call_forgotten); same rule as in run after T0048.

## Time
- 2026-12-31 14:04 → 14:21 task-investigator (17 min)


## Where it stands
- Study written: studies/T1232.md (base origin/main 46a18a489, worktree ../koopa-rs-t1232).
- No product code changed; trials in /tmp/T1232-study/.
- Next: feasibility-checker proves assumptions 1, 2, 4, 5 and judges the cut; PM to give UKC row ids and decide the cut (one task with slices A, B, D vs split D) and the T1125 order.

## Log
- 2026-12-31 14:05 task-investigator: read T1232, T0048 study/design/rows/review 1, T1125 study and reviews, T1243/T1149 found.md:121; read crates/cobaltite-ir/src/undefined.rs, checks.rs, cobaltite-java (undefined.rs, looks.rs, calls.rs, repeated.rs, Cobol.java), interp/llvm/native and runtime undefined texts, guides and three_ways differences.
- 2026-12-31 14:20 task-investigator: tried 20 IBM programs of apps/cobaltite-cli/tests/compile and T0048-review/ with target/debug/cobaltite (12-30 12:41, older than T0048 slice 1 and batch 302; Java undefined/CALL code read unchanged) in /tmp/T1232-study: Java stops at first CALL with part of a short record (F is used), refuses used longer parameters at translation (CALL with X, which is shorter than N), shows undefined R2 in silence after ON EXCEPTION; found Java lacks a reach check in a called program (tracks_undefined per program, watched_area refuses parameters) and refuses longer parameters in shared_storage/give/fits.
- 2026-12-31 14:21 task-investigator: study written in studies/T1232.md: 2 pages summary, 6 pages that say Java lacks it, code places in ir/interp/llvm/native/runtime/java/check-lint-graph, neighbours, affected (UKC-128 stops programs that run today; 32 three_ways differences lines go), 10 assumptions, cut A+B+D, estimate 3.5-5 h (was 2 h), 5 decisions. progress 15 (study written; feasibility and design remain).
- 2026-12-31 14:25 pm: study PM decisions: one task with cut A+B+D (lists + reach check fitting sizes; RETURNING marks; longer parameter not refused at translate, share record root), estimate 4.5 h; T1125 stays blocked (its uncommitted code not in main; re-evaluate later); rows UKC 135-180 registered; longer-parameter defined-rest scope per page.
