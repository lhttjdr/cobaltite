---
id: T0625
title: "OCCURS with SYNC on an item of odd length: element stride apart from the item length (RM/COBOL LR 12 pp. 139-140)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 1.2
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0596
claims: cobaltite-semantics layout/storage, subscripts in ir/interp/java/native
kind: code
phases: [study, design, code, unit]
---

## Brief

T0596 refuses OCCURS with SYNC on an item of odd length, though RM/COBOL Language Reference 12 pp. 139-140 define it: the layout has no stride separate from the item length. First check whether a program with plain MF options (IBMCOMP with SYNC, no DIALECT"RM") reaches this refusal: then tell the PM, it becomes high. Implement the stride through layout, subscripts, INDEX, SEARCH, group moves, graph offsets, run, native and Java; tests with pages; docs en/zh/ja.

## Time

## Log

- 2026-12-26 03:19 pm: created from the T0596 report.

## Result

## Notes for others
