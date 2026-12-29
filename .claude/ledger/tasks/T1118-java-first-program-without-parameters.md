---
id: T1118
title: Java goes on with empty parameters where run ends: the first program has USING and is run without them
short: Java：首个程序缺少参数时应停止
state: planned
priority: high
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

Wrong result: Java exit 0, run ends with 'P is used, but the program was called without it' (exit 3). 137 lines of three_ways/differences.tsv have this cause. First version f206bc639 (taken back from batch 294), returned by the review: see the note to a41397, points in the review of 2026-12-29 12:12 (ADDRESS OF, UNSTRING, STRING overflow, SIZE ERROR are not reached; FILE STATUS, RELATIVE KEY, ASSIGN are missed; READ INTO AT END in the guide).

## Log

- 2026-12-29 12:22 Read only (grammar-engineer), no code begun. Not from 7f2f38920: a smaller way. The parameters of the first program are always a `Cobol.Area`, so the check can stand where the bytes are read or written: `Area.storage()` looks at `calledWithout`, after "has no address"; `CobolSql.parameters` calls `calledWithout` for all without a description; `reach` keeps only the check of the length. That has UNSTRING, READ INTO, FILE STATUS, keys, ASSIGN, conditions and the programs in it. ADDRESS OF reads no bytes and gives the null address.
  - Places where Java reads too early: `Cobol.known(...)` before a statement (only if the parameter is there); STRING puts all texts together first (`string_by_items`, each only without an overflow; `take_clearing` too); `pieces.next(t())` of UNSTRING (the way with `hasNext`); UNSTRING DELIMITED BY T with a wrong POINTER.
  - Places where Java does not read and run stops: Q in `Q / K ON SIZE ERROR` with K = 0; a target in which the result does not fit, as run finds the target first; T passed by CALL (`shareWith`); INTO T of a STRING with a wrong POINTER.
  - 31 programs, most of them tried with run: ~/.cobaltite/patches/batch295/t1118/ (u*, a*, b*, c*.cbl).

## Time

## Result

## Notes for others
