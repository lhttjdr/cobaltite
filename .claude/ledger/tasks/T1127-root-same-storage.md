---
id: T1127
title: Root 6: the question whether two items share storage is answered in one place (ir shared.rs of T1045)
short: 根源：重叠判断分散在 8 处
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1127-shared-storage
branch: t1127-shared-storage
depends: [T1045]
claims: [design/shared-storage.md, design/cases/shared-storage.tsv, design/probes/shared-storage]
progress: 30
batch: 298
---

## Brief

Root and place: ~/.cobaltite/patches/roots.md, no. 6.

## Log
- 2026-12-30 00:25 Round 3 of the design, commit 554b1a9db: a pair whose places are found is asked at the start, others wait; LEADING measured (10,000 statements with cobc 3.2), a phrase behind LEADING refused where it reads a changed counter. SHS-062, 063 corrected, 092 to 097 new.
- 2026-12-30 00:14 Round 2 of the design: the nine points and the PM's decisions are in the page and the table (SHS-058 to 091). Commit 073bd4e2e. Tried with cobaltite.296 (run, check) and cobc 3.2; Java and compiled only read.
- 2026-12-30 PM: returned; slices 1 and 2 are coded after T1126 and T1017, so the task moves to batch 298.
- 2026-12-29 PM: this task is slices 1 and 2 of design/shared-storage.md; 3 to 8 are T1156. `gives_away` becomes one function for all dialects, made here, used by T1017. DFL-279 is changed in slice 4.
- 2026-12-29 23:59 Loop 1 written: design/shared-storage.md, 57 rows SHS-001 to 057, probes. Commit 1c134e09d. Tried with target/debug/cobaltite.296 (run, Java, check, some graphs) and cobc 3.2; compiled programs and batch 297 only read.

## Time
- 2026-12-30 00:17 → 2026-12-30 00:25 runtime-engineer (design, round 3)
- 2026-12-30 00:04 → 2026-12-30 00:14 runtime-engineer (design, round 2)
- 2026-12-29 23:26 → 2026-12-29 23:59 runtime-engineer (loop 1, design)

## Result
Loop 1, round 3, for the design review. 97 rows: 50 defect, 44 no-test, 2 ok, 1 unsettled. Slices: section 12 of design/shared-storage.md.

## Notes for others
- DFL-279 (graph: SAME AREA of MF is not shared) contradicts the run and HRLHLHPDF20A; it changes with slice 4.
- T1017: `Program::gives_away` should be one function for all dialects, not for MF only; slice 1 needs it.
- T1126: slices 1, 2 and 6 wait for it, slices 2 and 6 change held.rs, and slice 1 needs the checks of Java by operation. Its refusal of GnuCOBOL INSPECT TALLYING stays until slice 2.
