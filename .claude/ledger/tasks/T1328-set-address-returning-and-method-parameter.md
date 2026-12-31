---
id: T1328
title: SET ADDRESS OF an item whose storage is a RETURNING item or a parameter of a method
short: SET ADDRESS OF：RETURNING 项和方法参数的重定义
state: todo
priority: high
size: M
estimate_h: 6
owner: -
worktree:
branch:
depends: [T1140]
claims: []
progress: 0
batch: -
---

## Brief

CALLS-1922, 1923, 1927 (design/calls.md): valid by the pages (LR 6.4 pp. 261, 443; HRLHLHDPF602, HRLHLHPDFC03), refused as not supported yet since T1140.

Also, from the design review of T1135 (2026-12-31), a valid Micro Focus program which ends wrongly on main: a method USING B where B REDEFINES A and A gets an address by SET ADDRESS OF: `IF B = 7` before the SET ends `run` with "A is used, but it has no address" (B takes A's pointer). Trials: scratchpad t1135-review/three; points P18-P20 in selfcheck/T1135-points.md.

Then Java for methods (cut out of T1135): the matrix STICKY-LINKAGE (none, "1", "2"; by value, by reference) x address asked or set x set at each INVOKE or the first only; with STICKY-LINKAGE "1"/"2" and L set at the first INVOKE only, run keeps the link, Java stops at the second.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 22:17 pm: also S2 of studies/T1321.md: IBM method with SET ADDRESS OF a BY VALUE parameter writes over another item, status 0 (wrong data, first).
