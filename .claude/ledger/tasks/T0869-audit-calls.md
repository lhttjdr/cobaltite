---
id: T0869
title: Audit of finished work - CALL, parameters and return values
state: running
worktree: ../koopa-rs-t0869-audit-calls
branch: t0869-audit-calls
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 0
progress: 2
started: 2026-12-29 00:51
updated: 2026-12-29 00:51
depends: []
claims: [design/cases/calls.tsv]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: Micro Focus and Pro*COBOL programs: CALL literal and by name, USING BY REFERENCE, CONTENT, VALUE, OMITTED, RETURNING and GIVING, call conventions, prototypes, ENTRY, CANCEL and the state of a program called again, EXTERNAL, LOCAL-STORAGE, recursion, ON EXCEPTION, RETURN-CODE and the status of the run, lengths that differ between caller and callee.

1. Write the table from the manual, not from the code: `design/cases/calls.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

## Time
- 2026-12-29 00:51 → (open) runtime-engineer

## Log

## Result

## Notes for others
