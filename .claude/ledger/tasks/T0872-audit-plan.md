---
id: T0872
title: Audit of finished work - plan of the other areas
state: planned
priority: high
owner: pm
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
depends: []
claims: [design/cases/plan.tsv]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: order by risk (silent wrong results times use) after the yield of T0869 to T0871: files and locks between runs; MOVE, arithmetic and number formats; STRING, UNSTRING, INSPECT; tables, OCCURS DEPENDING, SEARCH, SORT; COPY, REPLACE and conditional compilation; directives and dialects; PL/SQL interpreter; OpenTP1; OpenESQL; CICS and DL/I; screens; Java parity by random programs; formatter keeps the meaning; lint false hits.

1. Write the table from the manual, not from the code: `design/cases/plan.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

## Time

## Log

## Result

## Notes for others
