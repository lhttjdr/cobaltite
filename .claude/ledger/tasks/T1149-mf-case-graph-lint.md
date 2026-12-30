---
id: T1149
title: Micro Focus CASE: check, graph and lint use the names as run does
short: MF CASE：检查与数据流用同一规则
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1149-case-linker
branch: t1149-case-linker
depends: [T0997]
claims: []
progress: 0
batch: 302
---

## Brief

Slice 2 of studies/T0997.md: with CASE they link CALL "s" to S today. Ids of the graph stay in capitals; sub and SUB in one project are told as ambiguous.

## Log

- 2026-12-30 12:48 started slice 1 (code); slice 2 after it

## Time

- 2026-12-30 12:48 → (open) runtime-engineer

## Result

## Notes for others

## Decision of the PM, 2026-12-30 12:45
D1: GnuCOBOL and LONGMIXED get rows, no code, in slice 1. Order: slices 1 and 2 before T1150.
