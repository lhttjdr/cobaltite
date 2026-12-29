---
id: T1087
title: CALL does not find PROGRAM-ID z"SUB", PROGRAM-ID c"SUB" or ENTRY z"E1"
short: MF：带前缀字面量的程序名找不到
state: planned
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [T1074]
claims: [crates/cobaltite-ir, crates/cobaltite-interp]
progress: 0
batch: 295
---

## Brief

Found in T1074 (its notes): run, compiled and Java; also CALL of z"SUB" is not compared with its prototype, and the language server index does not know ENTRY c"E1". Page first, rows, tests.

## Log

Also (from the review of T1074): prototypes.rs and called_as.rs still use `unquoted`, so a CALL of z"SUB" is not compared with its prototype; and the odd number of digits of an MF hexadecimal name (valid, HRLHLHCLANU014F001) is unknown to the graph: name it in docs/ai/graph-export/README.md or read it.

## Time

## Result

## Notes for others
