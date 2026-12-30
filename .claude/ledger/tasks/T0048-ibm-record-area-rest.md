---
id: T0048
title: "IBM: rest of the record area through pointers, and after a failed READ"
owner: runtime-engineer
state: planned
priority: high
size:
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
batch: 301
estimate_h: 4
---

## Brief

todo.md "Execute more of COBOL": using the rest of the record area after a shorter record is told only up to a statement not followed (ACCEPT, STRING, CALL), not through items pointing into the area, nor for files whose records all have the area's length; after a failed READ the whole area is undefined (Language Reference 6.4 "READ statement notes") and that is not told.

## Time

## Log

- 2026-12-29 pm: takes over T0468 (brief: tasks/done/T0468-ibm-record-area.md); its points are part of this task.

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: backlog check: 60 points, next batch: Micro Focus is met too, which the brief does not say; a refusal would stop MF programs which run today, so the policy is a decision.
