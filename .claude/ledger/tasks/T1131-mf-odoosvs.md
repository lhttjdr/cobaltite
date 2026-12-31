---
id: T1131
title: Micro Focus directive ODOOSVS - the count of a table changed by a statement
short: 指令 ODOOSVS
state: todo
priority: medium
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T1124]
claims: []
progress: 0
parent: T1124
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice F of T1124, split off: the design is in the Log of tasks/T1124-root-odo-length.md (about 50 rows). A change counts only if the object is numeric and the statement succeeded, so it needs a new operation in ir, interp, native and Java. Rows MDV-022 and 079 to 084 still say UDI014 while MDV-163 and the decision say that they count: settle them first. With a machine from the first step.

## Log

## Time

## Result

## Notes for others
