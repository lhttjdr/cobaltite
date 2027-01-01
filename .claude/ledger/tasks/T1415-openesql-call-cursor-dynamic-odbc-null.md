---
id: T1415
title: "OpenESQL: a NULL without an indicator at CLOSE of a call cursor, a dynamic CALL and ODBC CALL"
short: "OpenESQL：调用游标的 CLOSE、动态 CALL 和 ODBC CALL 取到 NULL 时"
state: planned
updated: 2027-01-01 13:45
priority: high
size: S
estimate_h: 3
owner: -
depends: [T1398]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
sprint: 2027-01-01
---

## Brief

- Slice S3 of studies/T1398.md: CLOSE of a call cursor and dynamic CALL (can_arise cursors/uses, compiled cost: looks in every OpenESQL EXECUTE/OPEN with host variables, D3), ODBC CALL (to_odbc.rs:910). After T1398.
- Same rule as T1398 D1 (b) and D4 (a).

## Log

## Time

## Result

## Notes for others
