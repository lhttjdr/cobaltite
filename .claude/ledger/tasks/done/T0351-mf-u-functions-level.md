---
id: T0351
title: "Micro Focus U functions: available from level 18 (ED 2.2 Update 2) for alphanumeric arguments, not 5.0/level 20"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 5
progress: 100
state: merged
worktree: ../koopa-rs-t0351-mf-u-functions
branch: t0351-mf-u-functions
depends: [T0349]
claims: [crates/cobaltite-ir/src/functions.rs, docs/compatibility.md]
evidence: tasks/T0346-mf-pic-u-research.md (GUID-B1074B5A); tasks/T0349-mf-pic-u-refusal.md (Open)
updated: 2026-12-23 16:15
commits: [1c4c21412]
started: 2026-12-23 16:10
finished: 2026-12-23 16:15
---

## Brief

compatibility.md ~1575 (en/zh/ja) says the MF U functions (ULENGTH, UPOS, USUBSTR, UVALID, UWIDTH, USUPPLEMENTARY) came with 5.0 / level 20; T0346 found ED/VC 2.2 Update 2, level 18, for alphanumeric UTF-8 arguments (GUID-B1074B5A). Check OF_MF in functions.rs (and wherever function levels are gated) and correct the level, with a test naming GUID-B1074B5A for MF:18 accepted and MF:17 not. Whether the functions are executed is T0336 S3; if they are refused at run time, the refusal must say "not executed yet", not "not in this version".

## Time

- 2026-12-23 16:10 → 16:15 runtime-engineer (5 min)

## Log

- 2026-12-23 pm: created from T0349 Open.

- 2026-12-23 16:12 runtime-engineer: the gate is OF_MF in crates/cobaltite-ir/src/functions.rs (not semantics/functions.rs as claimed; no other task claims it); moved the six U functions 20 → 18 with GUID-B1074B5A; known U functions now refused "not executed yet" (MF with the page) instead of the generic not supported; tests in crates/cobaltite-interp/tests/programs.rs functions_of_levels_of_micro_focus (MF:17, MF:2.2U1 refused as not had; MF:18, 2.2U2, 19, 20, MF not executed yet, no "does not have").
- 2026-12-23 16:14 runtime-engineer: EC2 programs 68/68, national 28/28, manual_pages 3/3, check --workspace --tests 0 warnings; commit 1c4c21412. progress 100 (brief steps done).

## Result

Commit 1c4c21412 in t0351-mf-u-functions (on 6c5331a54 of T0349).
- Code: crates/cobaltite-ir/src/functions.rs (OF_MF level 18; refusal "a function of UTF-8 text (Micro Focus from level 18, GUID-B1074B5A), which is not executed yet"; IBM 5.1+ gets the same text without the page). Test: crates/cobaltite-interp/tests/programs.rs.
- Tests (EC2): programs 68/68, national 28/28, manual_pages 3/3, cargo check --locked --workspace --tests 0 warnings.
- Docs: docs/{,zh/,ja/}compatibility.md (function levels list). compatibility-notes.md already said level 18.
- Open: executing the U functions is T0336 S3.

## Notes for others
- 2026-12-23 16:10 pm: dispatched from t0349-mf-pic-u 6c5331a54 to the T0349 author.
- 2026-12-23 16:15 pm: 1c4c21412 verified (contains T0349); ready-to-merge; supersedes the T0349 tip in the batch.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
