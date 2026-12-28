---
id: T0870
title: Audit of finished work - host variables, indicators, arrays and SQLCA of Pro*COBOL
state: running
worktree: ../koopa-rs-t0870-audit-hostvars
branch: t0870-audit-hostvars
priority: high
owner: procobol-engineer
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
depends: []
claims: [design/cases/procobol-host-variables.tsv]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: Pro*COBOL static and dynamic SQL against a real Oracle database: input and output of every USAGE and PICTURE that the guide allows, NULL and indicators, truncation, VARCHAR, host arrays and FOR, group items, cursors (open twice, fetch after the end, WHERE CURRENT OF, after COMMIT), SQLCA fields after each statement, WHENEVER, precompiler options which change a value (MODE, DBMS, PICX, UNSAFE_NULL, END_OF_FETCH, HOLD_CURSOR).

1. Write the table from the manual, not from the code: `design/cases/procobol-host-variables.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

## Time
- 2026-12-29 00:51 → (open) procobol-engineer

## Log
- 2026-12-29 00:51 procobol-engineer: started

- 2026-12-29 01:09 procobol-engineer: 113 programs with expected results written from the guide (numbers, characters, indicators, host tables, cursors, SQLCA, dynamic SQL), runner and an OCI probe ready; none run at the database yet. i-05e0c71f4d977f67c does not answer since 00:57 (load 958, 2 GB free at 00:59, a merge test in ~/t and ~/t-release)

## Result

## Notes for others
- 2026-12-29 01:09: i-05e0c71f4d977f67c times out during the ssh banner exchange (out of memory). T0870 waits for it or needs another machine with Oracle.
