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
started: 2026-12-29 01:59
updated: 2026-12-29 01:59
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: cursors, WHENEVER with its scope, SQLCA and SQLSTATE, precompiler options with their places, host arrays and FOR, dynamic SQL methods 1 to 4 with descriptors, AT with several connections, transactions. Host variables and indicators are T0870. Expected values measured on Oracle Database Free where the manual leaves them open; run and Java against the same database.

## Cases

## Time

- 2026-12-29 01:59 → (open) procobol-engineer

## Log

- 2026-12-29 01:59 procobol-engineer: started; machine i-066288a22ad88002b

## Result

## Note

Also: host variables that are parameters, SQLCA and the connection across programs, CANCEL with an open cursor; and the situations of T0871 "Review 1", E.
