---
id: T1395
title: "Graph: the id of a program changes when a COPY and then an INCLUDE between two programs are missing (program:PROGRAM/PB)"
short: "流程图：两个程序之间的 copybook 缺失时，后一个程序的编号会变"
state: planned
priority: high
size: S
estimate_h: 2
depends: [T1306]
claims: [crates/cobaltite-parser/, crates/cobaltite-graph/]
---

## Brief

- Where a COPY and then an INCLUDE are missing between two programs, the parser makes a program PROGRAM of them and nests the next program in it: its id is `program:PROGRAM/PB`, with the books there `program:PB`. The user's indexer keys by program: a missing book looks like one program gone and another new. Found by T1306, older than it.
- Done: the id of a program does not depend on books missing outside of it; incremental runs with the book coming and going give no deletion of PB; rows beside GRI-052 and 053; the guide sentence on this limit goes.

## Log

## Time

## Result

## Notes for others
