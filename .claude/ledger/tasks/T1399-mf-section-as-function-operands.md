---
id: T1399
title: "Micro Focus 9.0: a section used as a function beside items it changes: order in one expression and in MOVE"
short: "Micro Focus 9.0：把节当函数用、又改了旁边的项时，结果取决于先后顺序，没有提示"
state: planned
priority: high
size: M
estimate_h: 5
owner: -
depends: [T1339, T1397]
after: []
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- Slice 2 of studies/T1397.md: MOVE takes the sender first (a page); in one expression no page tells the order: refused if the value depends on it, by the set of items a section reads and writes (D2 a). Two sections which both show a line: told at the run (D3 b).

## Log

## Time

## Result

## Notes for others
