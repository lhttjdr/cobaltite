---
id: T1150
title: Micro Focus CASE: the default by level and platform, with the guide
short: MF CASE：按级别与平台的默认值
state: planned
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [T0997, T1149, T1223]
claims: []
progress: 0
---

## Brief

Slice 3 of studies/T0997.md: affected programs, tests and guide pages are listed there.

## Log

## Time

## Result

## Notes for others

## Decisions of the PM, 2026-12-30 12:45
D1: levels 16 and 17 with CASE and no platform named: a point of the policy, not a default for Windows (replaces the decision of 12-29). D2: no platform: only after T0771. D3: the user is told of the stops with UCA082 before slice 1 is merged.
- PM 2026-12-30, tell the user before the merge of slice 1: with T1223 slice 3 the UNIX default CASE gives no UCA082 stop any more; `PROGRAM-ID. sub.` with `CALL "SUB"` then finds nothing (ON EXCEPTION, or the run ends). Table of this task to correct. Needs T1223 slice 3, T1236 slice 1.
