---
id: T0914
title: Data flow - the way of an argument into a program that sets it on one path and then adds to it; DAT002 lost with RETURN-CODE
short: CALL 参数数据流遗漏
state: blocked
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0914-call-dataflow
branch: t0914-call-dataflow
depends: [T0867, T0878]
claims: [crates/cobaltite-semantics/src/calls.rs, crates/cobaltite-semantics/src/uses.rs]
size: S
estimate_h: 2
progress: 70
---

## Brief
From the second review of T0867 (programs and output: ~/.cobaltite/patches/batch291/t0867-review2/).
1. SUB `IF V = 1 MOVE 2 TO P. ADD 1 TO P.`: the data flow has only the way out of SUB, marked as sure; the way into it is missing (USING in Micro Focus and IBM, RETURNING). Cause: `Done.reads = reads || needs` in `calls::passed`: ADD is no read, and `needs` is false once a MOVE can come before it. Seen in the program flow of the backend (`DataTransfer`), not in the graph export.
2. `CALL 'SUB' USING A RETURNING A`, SUB `USING Q. DISPLAY Q. MOVE 3 TO RETURN-CODE.` without RETURNING in its header: DAT002 is lost, as the system area counts as a value given before SUB ends (`effect`, `does.is_needed &=`). Trial that worked: leave out `RETURNED` if the entry has no RETURNING, `returns_unknown` is false and `agrees` holds.
Neighbours: other statements which read and write (SUBTRACT, STRING POINTER, INSPECT TALLYING, PERFORM VARYING), group and field.

## Cases

Expected: the way of the argument, `both`, or `out` (only from SUB to the caller); L is the parameter. Each for USING (MF, IBM) and RETURNING (MF).

| Case | Expected | Row |
| --- | --- | --- |
| `IF V = 1 MOVE 2 TO L.` then ADD, SUBTRACT, MULTIPLY, INSPECT TALLYING or REPLACING, STRING POINTER, UNSTRING TALLYING, DISPLAY | both (HRLHLHDPF602) | RIF-040 |
| the same, then `CALL 'ADDS' USING L` | both | RIF-041 |
| every path sets L first: MOVE, both branches, INITIALIZE, COMPUTE, PERFORM VARYING L | out | RIF-042 |
| old value may stay: ON SIZE ERROR, `L(1:1)`, VARYING L FROM L, a loop, ADD before MOVE | both | RIF-043 |
| group and field | out if the MOVE covers what is used, else both | RIF-044 |
| `USING A RETURNING A`, SUB without RETURNING reads or adds to P; GIVING; group and field; through a third program | DAT002 (HRLHLHPDF804) | RIF-045 |
| the same, SUB does not need P, or gives it a value (one or two places of USING) | no remark | RIF-046 |
| the same, SUB has RETURNING and gives that item a value | no remark (HRLHLHDPF602) | RIF-047 |

Do not apply: run, compiled, Java (they do not use this); refusals (none). The graph export has no way of an argument from here.

## Time

- 2026-12-29 06:57 → 2026-12-29 07:00 runtime-engineer

## Log

- 2026-12-29 07:00 runtime-engineer: written, uncommitted, NOT built (no machine). `Effect::takes`, computed in uses.rs `taken`, `surely_sets`, `before`; `Done.reads` is now `takes`; `effect` leaves out the system area. Two tests, RIF-040 to 047, design, DAT002 in lint.md (en, zh, ja). To run: semantics, lint, backend, graph --lib, rules design_cases/manual_pages/docs_contents, cli graph and lint
- For the merge, calls.rs: fields `takes` in `Effect` and `Does`, doc of `Done.reads`, one expression in `passed`, three lines in `settled`, `effect` (UNKNOWN, `out`, `is_needed`, the join) and `settle`. T0879 adds functions before `passed` and splits `Linker::new`; T0976 changes `headers`: no line in common

## Result
