---
id: T0030
title: "Java: fewer numbers in Cobol.Area (set-before-use analysis)"
owner: java-engineer
state: todo
priority: low
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: [T0029]
claims:
  - crates/cobaltite-java/src/assigned.rs
evidence: []
commits: []
updated: 2026-12-21
kind: code
phases: [study, design, code, unit]
---

## Brief

todo.md "Translating to Java": ~190 numbers of the IBM programs are in an Area only because they are not known to be set first. Follow CALL BY REFERENCE into translated callees, REDEFINES and file records by bytes, MOVE of characters/into groups, loops that fill tables (proof conditions listed there; ~22 numbers), constants from start bytes.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
