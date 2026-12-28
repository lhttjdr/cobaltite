---
id: T0897
title: Audit of finished work - Pro*COBOL: cursors, errors, options, dynamic SQL, arrays
short: 补查：Pro*COBOL 语句
state: running
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0897-audit-procobol
branch: t0897-audit-procobol
depends: []
claims: [design/cases/procobol-statements.tsv]
size: M
estimate_h: 2
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: cursors, WHENEVER with its scope, SQLCA and SQLSTATE, precompiler options with their places, host arrays and FOR, dynamic SQL methods 1 to 4 with descriptors, AT with several connections, transactions. Host variables and indicators are T0870. Expected values measured on Oracle Database Free where the manual leaves them open; run and Java against the same database.

## Cases

## Log

## Result

## Note

Also: host variables that are parameters, SQLCA and the connection across programs, CANCEL with an open cursor; and the situations of T0871 "Review 1", E.
