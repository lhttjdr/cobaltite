---
id: T1321
title: IBM RECURSIVE program keeps a LINKAGE address at its next CALL
short: IBM：RECURSIVE 程序再次被调用时保留了旧地址
state: doing
priority: high
size: S
estimate_h: 4
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1321
branch: t1321
depends: [T1140]
claims: []
progress: 0
batch: -
---

## Brief

Found by the design review of T1140: on main an IBM RECURSIVE program keeps the address of a LINKAGE item at its next CALL (~/.cobaltite/scratch-moved/T1140-rev2/rec2.cbl shows A WXYZ twice), against Enterprise COBOL 6.4 Language Reference p. 18, Programming Guide p. 16. INITIAL is right; THREAD and methods were not tried.

Wider (T1140, 18:56): IBM keeps the address also with THREAD, after CANCEL and in a method (Language Reference p. 18), row CALLS-1925. With it: IBM method: a BY VALUE parameter has no value from the entry on when the method has a SET ADDRESS OF it, even one which is never reached (without it the value is there); GnuCOBOL INITIAL gives NULL at the second CALL where cobc 3.2 keeps the address, also after CANCEL (CALLS-1926).

## Log

## Time

## Result

## Notes for others
