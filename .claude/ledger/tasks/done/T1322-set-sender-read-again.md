---
id: T1322
title: MF and IBM: SET JX IX TO TI(JX) reads the sender again for each receiver
short: SET 多个目标时，发送项被重复取值
state: dropped
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the design of T1156: stt.cbl shows 2, by IBM 6.4 LR p. 470 and HRLHLHPDFC03 it is 3; run, compiled and Java, without a word. See selfcheck/T1156-logs. Look at each statement with several receivers (MOVE, ADD, COMPUTE are said to be right).

## Log

- 2026-12-31 20:08 pm: dropped: designed and coded in T1156, slice 2b1 (rows SHS-211, 215 to 221).

## Time

## Result

## Notes for others
