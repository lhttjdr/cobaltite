---
id: T0884
title: Compiled programs - GOBACK GIVING of an item which is not COMP-5; GIVING T(I) with an I the callee changes
short: 编译版 GOBACK GIVING
state: planned
priority: high
owner: runtime-engineer
worktree: 
branch: 
depends: [T0866]
claims: []
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 2 and 6 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Defect 6 is in run and compiled programs; Java is right. T0868 has only the exit status.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Log

## Result

## Changed by the review of T0869

Defect 6 (calls-161) has no page: `unsettled`, run is not changed to match Java; search and register the point for the three ways. 090, 172, 177 are in doubt (review B).

## From the review of T0866

Also a part of an item, a pointer and ADDRESS OF given back to a CALL without GIVING: compiled programs refuse them until this task, see point 1 of "Review 1" in the T0866 file.
