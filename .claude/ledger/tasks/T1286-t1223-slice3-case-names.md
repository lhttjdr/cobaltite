---
id: T1286
title: T1223 slice 3: CASE-aware program names
short: MF CASE：程序名大小写余下部分
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1223]
claims: []
progress: 0
batch: 305
---

## Brief

Third slice of T1223 (CASE-aware names): with CASE a program named in another case must be found; on main with CASE an unquoted PROGRAM-ID sub stops UCA082 for CALL "sub" and "SUB" with ON EXCEPTION, CANCEL, SET TO ENTRY, ADDRESS OF PROGRAM (tries in studies/T1150.md Checked R1); design slices for call/on exception/cancel/set/address of; base on the tree after batch 304; rows of design/cases/calls.tsv (use CALLS 1656-1662 of T1223's range).

## Log

## Time

## Result

## Notes for others
