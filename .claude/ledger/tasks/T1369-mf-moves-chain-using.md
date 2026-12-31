---
id: T1369
title: Micro Focus: CHAIN USING moves with the rules of MOVE
short: MF：CHAIN USING 按 MOVE 规则
state: todo
priority: high
size: S
estimate_h: 5
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Slice 3 of studies/T1272.md.

## Log

- 2026-12-31 22:25 feasibility-checker: feasibility: PASS; one free function in the ir crate, taken out of move_to (no call of move_to possible); more wrong data (sign lost, COMP-3), and CHAIN "T" USING Q P gives def/def in run only; estimate 5 h; "Checked" in studies/T1305.md
- 2026-12-31 23:19 internal-designer: design 86401539dd in t1369 (design/calls.md "The values of CHAIN USING", design/move-arithmetic.md), rows CALLS-2010 to 2042; 572 pairs of kinds as CHAIN and as MOVE; found beside the study: the table of kinds (PIC A), the length of OCCURS DEPENDING ON, a called program which chains back is wrong in compiled too

## Time

- 2026-12-31 22:27 → 2026-12-31 23:19 internal-designer (T1369 and T1305 together)

## Result

## Notes for others
- 2026-12-31 22:08 pm: Also slice 1 of studies/T1305.md (its study holds for this task): CHAIN USING bypasses MOVE (interp/lib.rs:1354-1400, llvm/emit.rs:4062); COMP-1/COMP-2 to PIC X and COMP-2 to a group panic, COMP-5 to a group shows a wrong value. Does not wait for T1368: use the same function as T1272.
- 2026-12-31 22:26 pm: refusals stay at the statement; the defect of a chained program's own CHAIN USING (run) belongs here; 5 h.
- 2026-12-31 23:23 pm: decisions on return 1: allowed by the page and only not done in MOVE keeps running; UAR021, UDI033 by the user's policy (refused, acceptable); level 66 THRU is a group for MOVE and CHAIN, corrected here.
