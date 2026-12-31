---
id: T1309
title: MF: MOVE of a pointer AS typedef is refused (valid)
short: MF：MOVE 指针 AS 类型 被拒绝（合法写法）
state: doing
priority: high
size: M
estimate_h: 5.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1309
branch: t1309
depends: []
claims: []
progress: 45
---

## Brief

The page names MOVE beside SET for pointer coercion (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0); MOVE P1 AS T TO P2 is refused with a message, on main too (design/data-descriptions.md says not yet). Two rare points with it, from the review of delivery 306: is_class looks at classSpecifier of the REPOSITORY and not at the CLASS-CONTROL paragraph; SET ADDRESS OF L AS KIND3 TO P2 with an unknown name can still be told 'the types must match, which AS can make them'.

## Log

- 2026-12-31 22:01 study written: studies/T1309.md: main refuses every MOVE of a pointer for Micro Focus (ir/src/pointers.rs:516), not only AS; SET P2 AS an unknown name runs without a word; M, not S
- 2026-12-31 23:10 feasibility PASS with additions (study section 9): the analyses that know SET alone belong to slice 1, 5.5 h; A1, A2 open; points in selfcheck/T1309-points.md
- 2026-12-31 23:42 internal-designer: design 045fdd7c62 in t1310: one tree and two functions for SET and MOVE, types_match, rows run as SET (no build of MOVE); a fifth reader found: the check of missing arguments; texts of the guide in selfcheck/T1309-logs/with-the-code.md
- 2026-12-31 23:53 internal-designer: design handed in again after the first return, e7f334e409

- 2027-01-01 00:51 runtime-engineer: code, tests, guide written in the scratch worktree koopa-rs-t1309c (on top of T1310), not committed in t1310; first step DAT-940 to 945: MOVE is as SET in run, compiled and Java

## Time

- 2026-12-31 21:16 → 2026-12-31 22:01 task-investigator (T1309 and T1310 together, 36 min of it waiting for the build of main)
- 2026-12-31 22:03 → 2026-12-31 23:10 feasibility-checker (T1309 and T1310 together, most of it waiting for the build and the pool)
- 2026-12-31 23:08 → 2026-12-31 23:42 internal-designer (T1310 and T1309 together)
- 2026-12-31 23:48 → 2026-12-31 23:53 internal-designer (T1310 and T1309 together)

## Result

## Notes for others
- 2026-12-31 23:08 pm: study passed; the CLASS-CONTROL correction stays out (that SET runs today and looks valid); graph, uses, one_storage, given, forbidden, cics belong to slice 1; after T1140 (delivery 308).
