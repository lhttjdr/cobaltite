---
id: T0885
title: CALL - valid code refused: parameters in WORKING-STORAGE, COMMON programs, PROGRAM-ID AS, ADDRESS OF, OMITTED, ENTRY
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0885-call-refused
branch: t0885-call-refused
depends: [T0869]
claims: [PROCEDURE DIVISION USING, finding of programs, CALL arguments ADDRESS OF and OMITTED, SET TO ENTRY]
size: L
estimate_h: 4
actual_min: 0
progress: 0
started: 2026-12-29 01:20
updated: 2026-12-29 01:20
---

## Brief

Defects 11 to 16 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- Run, compiled and Java alike; check, lint and graph know the forms too. T0866 changes the lowering of GIVING of GOBACK, EXIT PROGRAM and STOP RUN: stay out of it.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time
- 2026-12-29 01:20 → (open) runtime-engineer

## Log
- 2026-12-29 01:20 runtime-engineer: started

## Result
