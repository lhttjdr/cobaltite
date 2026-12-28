---
id: T0912
title: Pro*COBOL - values in host variables: NULL, floating point, STRING, JUSTIFIED, conversions
short: Pro*COBOL 变量取值与转换
state: planned
priority: high
owner: procobol-engineer
worktree:
branch:
depends: [T0870, T0911]
claims: []
size: M
estimate_h: 6
progress: 0
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). S5, S6, S7, S8, R4, R6, R7, R9. What Oracle writes at the address of an item does not follow the rules of MOVE: also RETURNING, OUT binds of blocks and CALL, and OpenESQL through ODBC.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases

## Time

## Log

## Result

- From T0906: UPDATE or DELETE without WHERE sets SQLWARN(5) by chapter 5 of the guide; the table of chapters 8 and 9 calls SQLWARN4 "no longer in use". Settle which field it is (count from 0 or 1), correct or register it, with a row.
