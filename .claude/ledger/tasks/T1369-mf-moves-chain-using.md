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

## Time

## Result

## Notes for others
- 2026-12-31 22:08 pm: Also slice 1 of studies/T1305.md (its study holds for this task): CHAIN USING bypasses MOVE (interp/lib.rs:1354-1400, llvm/emit.rs:4062); COMP-1/COMP-2 to PIC X and COMP-2 to a group panic, COMP-5 to a group shows a wrong value. Does not wait for T1368: use the same function as T1272.
- 2026-12-31 22:26 pm: refusals stay at the statement; the defect of a chained program's own CHAIN USING (run) belongs here; 5 h.
