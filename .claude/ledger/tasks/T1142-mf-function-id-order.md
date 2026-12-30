---
id: T1142
title: MF user functions, slice 2: order of evaluation and points looked at in the run
short: MF 自定义函数：求值顺序
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1142-functions
branch: t1142-functions
depends: [T0966]
claims: []
progress: 40
batch: 302
---

## Brief

Slice 2 (41 rows) of design/mf-user-functions.md, whose design passes with T0966. Code and tests of the rows which the page lists for the slice; its gate is opened.

## Log

- 2026-12-30 13:04 task-investigator: study written, studies/T1142.md; points of slice 1, selfcheck/T1142-points.md. No code.
- 2026-12-30 13:59 internal-designer: design handed in, 062280cef in t1142-functions: slice 1b of design/mf-user-functions.md, 31 rows (MUF-078, 103, 104, 330 to 357). docs tests 11/11. New beside the study: a unit with RECURSIVE or LOCAL-STORAGE changes its own items when it is called again (rule 4, MUF-356); the question "given away" has its answer already, Program::gives_away. Affected: none; the text of UCA081 gets the way out. T1127: MUF-357 and SHS-069 expect URR061.
- 2026-12-30 14:30 internal-designer: design after review 1 handed in, f9c791a5f: missing dimension = kind of operand (registers, index); rules 2 and 3 by gives_away of the function; RETURN-CODE asked at the look, exit status included; new: STICKY-LINKAGE"2" with an argument left out (MUF-358, runs today with a silent value, refused then). Rows 330 to 365.
- 2026-12-30 14:37 internal-designer: P19 answered, 86cc6cea8: one scope, the family, for rules 3, 4 and STICKY-LINKAGE.
- 2026-12-30 14:38 runtime-engineer: code begins; base batch301 98724459f merged into t1142-functions.

## Time

- 2026-12-30 13:16 → 13:59 internal-designer (43 min, T1143 included)
- 2026-12-30 14:11 → 14:30 internal-designer (both tasks together)
- 2026-12-30 14:38 → (open) runtime-engineer (code)

## Result

## Notes for others

## Cut and decisions (PM, 2026-12-30)

This task: slice 1. Decision 1: until slice 2 the run stops at the end of a function that set another RETURN-CODE than the caller has. MUF-246 is settled by the page: design and row are corrected here. Rest: T1200.
- 2026-12-30 pm: decisions after the feasibility: R by reference before it has a value: refused at the CALL as today, with the remedy (MOVE to R first). MUF-104: refused only in the run, as MUF-103. The points P11 to P15 of selfcheck/T1142-points.md correct the study.
- 2026-12-30 pm: with CALL in a function, its argument is given away: row SHS-069 of design/shared-storage.md becomes a stop then (T1127).
- 2026-12-30 14:36 pm: MUF-347 (exit status is a look at RETURN-CODE) and MUF-358 (refused, told) accepted; T1200 slice 2 settles the first.
