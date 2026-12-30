---
id: T0048
title: "IBM: rest of the record area through pointers, and after a failed READ"
owner: runtime-engineer
state: running
priority: high
size: S
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-interp/src/files/**
evidence: []
commits: []
updated: 2026-12-21
batch: 302
estimate_h: 2
---

## Brief

todo.md "Execute more of COBOL": using the rest of the record area after a shorter record is told only up to a statement not followed (ACCEPT, STRING, CALL), not through items pointing into the area, nor for files whose records all have the area's length; after a failed READ the whole area is undefined (Language Reference 6.4 "READ statement notes") and that is not told.

## Time
- 2026-12-30 12:26 → 12:44 task-investigator (study of T1158 and T0048 together, 18 min)

- 2026-12-30 12:48 → 13:02 feasibility-checker

## Log
- 2026-12-30 13:02 feasibility-checker: **slice 1 PASS** with the rule of studies/T0048.md section 9; **slice 2 RETURN**: not before slice 3, as `refused_calls` would refuse valid programs before the run (`g/keepone`). Assumption 1 is refuted as written (the IR has no length, and a program called passes its parameter on), but one field and one function in cobaltite-ir give it to run, compiled and Java. Points P11 to P14 added.
- 2026-12-30 12:44 task-investigator: study written, studies/T0048.md: one point of the brief closed, three open, one new (a valid CALL stops); 4 slices; slice 1 = what a CALL uses; points in selfcheck/T0048-points.md.

- 2026-12-29 pm: takes over T0468 (brief: tasks/done/T0468-ibm-record-area.md); its points are part of this task.

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 13:02 feasibility-checker: new defect, wrong result today: a RECURSIVE caller reads a shorter record while the program called has its record; undefined bytes are shown in silence, run and compiled (`~/.cobaltite/scratch-moved/T0048-feas/g/rec.cbl`). Fits slice 3.
- 2026-12-30 04:24 pm: backlog check: 60 points, next batch: Micro Focus is met too, which the brief does not say; a refusal would stop MF programs which run today, so the policy is a decision.

## Decisions of the PM, 2026-12-30 13:05
Batch 302: slice 1 (a valid program stops at the CALL), after feasibility of its assumption (each way knows the parameter lengths at the CALL); then slice 2. Slice 4 (use of the area after a failed READ): first the web search, then a point of the policy; as it stops MF programs which run today, the user is asked with the result of the search.
- 2026-12-30 13:05 pm: this task is slice 1 only; slices 3, 2, 4 are T1184, T1185, T1186.
