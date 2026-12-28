---
id: T0871
title: Audit of finished work - data flow and graph for the indexer
state: running
worktree: ../koopa-rs-t0871-audit-dataflow
branch: t0871-audit-dataflow
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
depends: []
claims: [design/cases/dataflow.tsv]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: what the indexer reads: reads and writes of every statement (MOVE CORRESPONDING, group and REDEFINES overlap, reference modification, subscripts, INSPECT, STRING, UNSTRING, SEARCH, SORT procedures, READ INTO, WRITE FROM, ACCEPT, EXEC SQL, EXEC CICS), flow through PERFORM, GO TO DEPENDING, ALTER, EXIT, declaratives and called programs, SQL lineage of columns; expected edges written by hand from the program, not taken from the output.

1. Write the table from the manual, not from the code: `design/cases/dataflow.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

## Time
- 2026-12-29 00:50 → (open) runtime-engineer

## Log
- 2026-12-29 00:50 runtime-engineer: started

## Result

## Notes for others
