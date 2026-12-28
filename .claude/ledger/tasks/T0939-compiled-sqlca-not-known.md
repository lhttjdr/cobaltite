---
id: T0939
title: Compiled programs stop at a failing statement if they look anywhere at a field of the SQLCA that is not known
short: 编译版 SQLCA 其余字段
state: planned
priority: high
size: M
estimate_h: 3
owner: procobol-engineer
depends: [T0909, T0911]
claims: []
progress: 0
---

## Brief

A compiled program that looks anywhere at SQLSTATE, SQLWARN, SQLERRD(5), SQLERRM or a field of the ORACA stops at the first statement which leaves that field unknown, although it may look only after `IF SQLCODE = 0`; `run` stops where it looks. T0909 did it right for SQLERRD(3) (a mark, checked at the look): the same for these fields, with the rows T0909 has. Also UKC-051: STRING, UNSTRING, INSPECT and functions on bytes not known end a compiled program, where `run` moves them on.

## Time

## Log

## Result

## Notes for others
