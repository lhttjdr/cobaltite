---
id: T0868
title: Micro Focus - status of the run from GIVING of GOBACK, STOP RUN: usage of the item and RTNCODE-SIZE
short: 退出码的类型和大小
state: running
worktree: ../koopa-rs-t0868-status-of-run
branch: t0868-status-of-run
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
depends: [T0866]
claims: [end of the run in cobaltite-ir, -interp, -native, -java; RTNCODE-SIZE]
---

## Brief

Found by the look at the case table of T0866 (probed with the debug binary, 2026-12-29):

1. In the first program `GOBACK GIVING RC` with S9(9) COMP is taken without a check, and `GIVING E` with X(4) 'ABCD' exits 65. FC06: the item has the type and usage which the system expects, normally S9(9) COMP-5. A CALL checks the usage, the end of the run does not: a silent wrong status. Settle X(4), COMP, COMP-3, DISPLAY and POINTER: refuse, register a point, or justify the conversion by a page. RETURN-CODE itself (COMP) and level 78 must go on.
2. `$SET P64 RTNCODE-SIZE"4"` with `GIVING R5` (S9(9) COMP-5) is refused ("has to have the 8 bytes"). By FC06 the size follows RTNCODE-SIZE (default 4, P64 sets 8: HRCDRHCDIR5S), so valid code is refused. Sizes 4 and 8, with and without P64.

Take care: point 1 may stop programs which run today; name them in the report and in the guide with a remedy.

## Cases

## Time

## Log

## Result

## Notes for others

## Added by the PM

- design/giving.md is missing (only the case table exists): write it here, with the points of T0858 and T0866.
- GIV018 (GOBACK of a whole item which is not COMP-5, first program) has no test.
