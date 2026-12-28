---
id: T0967
title: Micro Focus directives - wrong results without a message: RETURN-CODE by reference, INIT-BY-TYPE, CASE, KEYCHECK
short: MF 指令：悄悄出错的结果
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0896-audit-mf-directives
branch: t0967-mf-directives-results
depends: [T0896]
claims: [RETURN-CODE, DEFAULTBYTE, CALL names, KEYCHECK in interp, java, native]
progress: 0
batch: 293
---

## Brief

1. RETURN-CODE passed BY REFERENCE has the wrong byte order (HRCDRHCDIR5S, GUID-A34A0AD2): S9(9) COMP of the callee sees 16777216 for 1. 2. INIT-BY-TYPE does nothing with DEFAULTBYTE"0", CHARSET"EBCDIC", MS (GUID-FC6FFD2F). 3. CALL "s" finds S on platform unix though CASE is the default (HRCDRHCDIR1R); calls-128 pins the wrong behaviour. 4. KEYCHECK: OPEN with fewer or more alternate keys gives 00 for 39 (HRCDRHCDIR3Z). 5. STICKY-LINKAGE"1" loses the parameter at an ENTRY without USING. 6. BOUND checks each subscript, not the composite one only. run, compiled, Java. Details with page, expected and place: section Defects of tasks/T0896-audit-mf-directives.md; the rows are in design/cases/mf-directives.tsv of that branch and go from defect to ok.

## Log

## Time

- 2026-12-29 06:17 → (open) runtime-engineer

## Result

## Notes for others

## Notes for others (pm, 2026-12-29)
Taken in too: defects 17 (INIT-BY-TYPE, MDR-113, 114) and 18 (NOIOCONV with WRITE FROM a number, MDR-223) of T0896. 16 (OLDNEXTSENTENCE in Java) is corrected by T0927.
