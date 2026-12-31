---
id: T1328
title: SET ADDRESS OF an item whose storage is a RETURNING item or a parameter of a method
short: SET ADDRESS OF：RETURNING 项和方法参数的重定义
state: todo
priority: high
size: M
estimate_h: 7.8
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

- 2026-12-31 22:49 task-investigator: studies/T1328.md written. S1 (IBM, wrong data, 0.8 h) can be done alone now; S2 methods by the rules of programs, S3 Java, S4 RETURNING, together 7.8 h. Trials: ~/.cobaltite/scratch-moved/T1328/.

## Time

- 2026-12-31 22:26 → 22:49 task-investigator, loop 0 study
- 2026-12-31 22:49 → (open) feasibility-checker

## Result

## Notes for others
- 2026-12-31 22:17 pm: also S2 of studies/T1321.md: IBM method with SET ADDRESS OF a BY VALUE parameter writes over another item, status 0 (wrong data, first).
- 2026-12-31 22:49 pm: D1 yes (UCA078 in methods too), D2 yes (STICKY-LINKAGE for methods as for programs), D3 refuse by default until searched. S1 (IBM, 0.8 h) first and alone; S2 after T1140; S3 after T1135; S4 later. T1325 closes with T1135.
