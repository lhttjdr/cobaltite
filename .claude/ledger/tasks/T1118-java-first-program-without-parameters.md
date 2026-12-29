---
id: T1118
title: Java goes on with empty parameters where run ends: the first program has USING and is run without them
short: Java：首个程序缺少参数时应停止
state: running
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

- 2026-12-29 pm: takes over T0778 (brief: tasks/done/T0778-java-reach-and-or.md); its points are part of this task.

- 2026-12-29 12:22 Read only (grammar-engineer), no code begun. Not from 7f2f38920: a smaller way. The parameters of the first program are always a `Cobol.Area`, so the check can stand where the bytes are read or written: `Area.storage()` looks at `calledWithout`, after "has no address"; `CobolSql.parameters` calls `calledWithout` for all without a description; `reach` keeps only the check of the length. That has UNSTRING, READ INTO, FILE STATUS, keys, ASSIGN, conditions and the programs in it. ADDRESS OF reads no bytes and gives the null address.
  - Places where Java reads too early: `Cobol.known(...)` before a statement (only if the parameter is there); STRING puts all texts together first (`string_by_items`, each only without an overflow; `take_clearing` too); `pieces.next(t())` of UNSTRING (the way with `hasNext`); UNSTRING DELIMITED BY T with a wrong POINTER.
  - Places where Java does not read and run stops: Q in `Q / K ON SIZE ERROR` with K = 0; a target in which the result does not fit, as run finds the target first; T passed by CALL (`shareWith`); INTO T of a STRING with a wrong POINTER.
  - 31 programs, most of them tried with run: ~/.cobaltite/patches/batch295/t1118/ (u*, a*, b*, c*.cbl).
- 2026-12-29 Compared by reading with batch295/java-295 (tree koopa-rs-java-values-294, 6a0678cee; not run). It covers the silent wrong result; close it with java-295:
  - Stops where run stops, same text: MOVE, DISPLAY, ADD, COMPUTE without a division, INITIALIZE, INSPECT, ACCEPT, SET, GO TO, conditions one by one (AND, OR, EVALUATE).
  - Refused before the first statement (`cannot_start_without`), so never silent: STRING, UNSTRING, a division, a computation with ON SIZE ERROR, READ INTO, FILE STATUS, RELATIVE KEY, ASSIGN, LINAGE, SQL, a part passed by CALL, contained programs. With `[[parameters]]` they run.
  - Lost by that against main: u1, u2, u3, u5, u5b came to their end in Java as in run and are now refused. The guide says so. The check where the bytes are read (tree koopa-rs-t1118, not compiled) would run them; it belongs to step B of root 1.
  - Left, not covered: `SET P TO ADDRESS OF T` for a missing T (u6). ir/unknown.rs `places` gives `Address::Of`, so Java writes `Cobol.known(t())` before the SET and ends with "a record is used, but it has no address"; run gives NULL. Seen with the built program of main; the lines are the same in java-295. `IF ADDRESS OF T = NULL` has no such line (u9). Rows needed: SET and IF with ADDRESS OF a missing parameter; the patch is Java leaving out `Address::Of` in `unknown_before`.
  - Left, text only: a use of T in a program with ADDRESS OF T says "a record is used" in Java, "T is used" in run.

## Time

## Result

## Notes for others
