---
id: T1321
title: IBM RECURSIVE program keeps a LINKAGE address at its next CALL
short: IBM：RECURSIVE 程序再次被调用时保留了旧地址
state: todo
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: [T1140]
claims: []
progress: 0
batch: -
---

## Brief

Found by the design review of T1140: on main an IBM RECURSIVE program keeps the address of a LINKAGE item at its next CALL (~/.cobaltite/scratch-moved/T1140-rev2/rec2.cbl shows A WXYZ twice), against Enterprise COBOL 6.4 Language Reference p. 18, Programming Guide p. 16. INITIAL is right; THREAD and methods were not tried.

## Log

## Time

## Result

## Notes for others
