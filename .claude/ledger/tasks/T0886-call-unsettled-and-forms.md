---
id: T0886
title: CALL - same name twice, parameter that redefines another, RETURN-CODE of a contained program; ENTRY USING, CHAIN, SET TO FALSE
short: CALL 同名参数、CHAIN
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0886-call-same-names
branch: t0886-call-same-names
depends: [T0885]
claims: []
size: M
estimate_h: 3
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 8, 9 and 10 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- 8 to 10: search the manuals first (skill `evidence-search`), then a registered point; run, compiled and Java the same.
- ENTRY USING, CHAIN and SET ... TO FALSE are refused though pages allow them (T0869, Open): say which and implement them; split if large.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Log

## Result

## Added by the review of T0869

Defect 10 is a defect (review B). Rows 009 010 103 105 109 145 146 147 are allowed by the pages. The callee that reads RETURN-CODE as argument (review F).
