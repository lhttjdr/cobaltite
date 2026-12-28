---
id: T0914
title: Data flow - the way of an argument into a program that sets it on one path and then adds to it; DAT002 lost with RETURN-CODE
short: CALL 参数数据流遗漏
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0914-call-dataflow
branch: t0914-call-dataflow
depends: [T0867, T0878]
claims: [crates/cobaltite-semantics/src/calls.rs]
size: S
estimate_h: 2
progress: 0
---

## Brief
From the second review of T0867 (programs and output: ~/.cobaltite/patches/batch291/t0867-review2/).
1. SUB `IF V = 1 MOVE 2 TO P. ADD 1 TO P.`: the data flow has only the way out of SUB, marked as sure; the way into it is missing (USING in Micro Focus and IBM, RETURNING). Cause: `Done.reads = reads || needs` in `calls::passed`: ADD is no read, and `needs` is false once a MOVE can come before it. Seen in the program flow of the backend (`DataTransfer`), not in the graph export.
2. `CALL 'SUB' USING A RETURNING A`, SUB `USING Q. DISPLAY Q. MOVE 3 TO RETURN-CODE.` without RETURNING in its header: DAT002 is lost, as the system area counts as a value given before SUB ends (`effect`, `does.is_needed &=`). Trial that worked: leave out `RETURNED` if the entry has no RETURNING, `returns_unknown` is false and `agrees` holds.
Neighbours: other statements which read and write (SUBTRACT, STRING POINTER, INSPECT TALLYING, PERFORM VARYING), group and field.

## Cases

## Time

## Log

## Result
