---
id: T1398
title: "OpenESQL: a NULL without an indicator in SELECT INTO and CALL is refused in all three ways with misleading words"
short: "OpenESQL：SELECT INTO 和 CALL 取到 NULL 且无指示变量时被误拒，提示也不对"
state: running
priority: high
size: S
estimate_h: 3
owner: task-investigator
depends: [T1379]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- Found by the study of T1379 (studies/T1379.md: table of all statements and front ends). FETCH is T1379; SELECT INTO and CALL are refused in run, compiled and Java with words which do not tell the cause.
- Done: one rule for every statement which gives a value to a host variable, by the pages named there; guide in three languages; tests in three ways.

## Log

## Time

## Result

## Notes for others
