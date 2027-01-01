---
id: T1321
title: IBM RECURSIVE program keeps a LINKAGE address at its next CALL
short: IBM：RECURSIVE 程序再次被调用时保留了旧地址
state: blocked
wait_reason: "等 T1135 的单元测试"
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1321
branch: t1321
depends: [T1135]
claims: []
progress: 0
batch: -
---

## Brief

Found by the design review of T1140: on main an IBM RECURSIVE program keeps the address of a LINKAGE item at its next CALL (~/.cobaltite/scratch-moved/T1140-rev2/rec2.cbl shows A WXYZ twice), against Enterprise COBOL 6.4 Language Reference p. 18, Programming Guide p. 16. INITIAL is right; THREAD and methods were not tried.

Wider (T1140, 18:56): IBM keeps the address also with THREAD, after CANCEL and in a method (Language Reference p. 18), row CALLS-1925. With it: IBM method: a BY VALUE parameter has no value from the entry on when the method has a SET ADDRESS OF it, even one which is never reached (without it the value is there); GnuCOBOL INITIAL gives NULL at the second CALL where cobc 3.2 keeps the address, also after CANCEL (CALLS-1926).

## Log

- 2027-01-01 02:01 pm: design waits for T1135 (unit test runs); no new COBOL task before the new board (T1297) shows the live tasks

- 2026-12-31 22:17 task-investigator: studies/T1321.md submitted: root Based::unlinked (Micro Focus only), graph keeps_link, THREAD without effect; IBM CANCEL is right (CALLS-1925 is wrong there); method BY VALUE writes over other data; GnuCOBOL INITIAL and CANCEL. Compiled programs read only, no fitting native library.
- 2026-12-31 23:52 feasibility-checker: S1 passed; new: RETURN-CODE and SORT-RETURN are not reset for RECURSIVE and THREAD (LR p. 18), same condition; no compiled trial, no machine. studies/T1321.md, 9.

## Time

- 2026-12-31 21:17 → 22:17 task-investigator, loop 0 study (60 min for T1321 and T1320 together, about half of it waiting for the build)
- 2026-12-31 22:26 → 2026-12-31 23:52 feasibility-checker (T1321 and T1320 together, about an hour of it waiting for the pool)

## Result

## Notes for others
- 2026-12-31 22:17 pm: S1 (IBM, 1.5 h) here, after T1135; S2 goes to T1328, S3 is T1375.
- 2026-12-31 23:53 pm: RETURN-CODE and SORT-RETURN (LR 6.4 p. 18, same condition) belong to S1: 2 h.
