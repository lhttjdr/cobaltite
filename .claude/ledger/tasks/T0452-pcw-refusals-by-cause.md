---
id: T0452
title: "PCW 1.1 class library: reduce the 98 refusals by cause (class init 25, REMAINDER 12, RETURNING address 15, ...)"
owner: runtime-engineer
priority: low
size: L
estimate_h: 3
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: 
claims:
kind: code
phases: [study, design, code, unit]
---

## Brief

From docs/todo.md (item group 1 in tasks/T0451-todo-cleanup.md Result). PCW 1.1 class library: reduce the 98 refusals by cause (class init 25, REMAINDER 12, RETURNING address 15, ...). Start with the todo entry and the merged task named there; research first where the manual is unclear (manual-researcher, browser search included).

## Time

## Log

- 2026-12-25 08:22 pm: created from T0451's list of open todo items without a task (user: every todo item needs a task).

## Result

## Notes for others
- 2026-12-25 08:42 pm: from T0451: oo-micro-focus.md (Run-time routines of the class library) says CALL "oops..." routines are refused, with no test yet; add a test that drives such a CALL to its refusal and checks the message. Source: tasks/T0451-todo-cleanup.md
