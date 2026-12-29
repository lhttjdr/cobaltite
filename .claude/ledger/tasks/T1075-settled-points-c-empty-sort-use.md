---
id: T1075
title: Micro Focus: two points settled by the web search - c"" is one space (UDT063), SORT goes on after a USE procedure (UFI043)
short: MF：两处已查明的行为
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0965]
claims: [crates/cobaltite-ir, crates/cobaltite-rules (unspecified), crates/cobaltite-java]
progress: 0
batch: 295
---

## Brief

Evidence: docs/evidence/micro-focus.md#mf-web-search-of-points (1cd72680a). UDT063: c"" is one space in native code (COBCH1178 son1742953227627, COBCH1010 qbf1742953214218): run it, retire the code. UFI043: SORT goes on after the USE procedure unless SORT-RETURN is set to 16 (HRLHLHPDFC04); the file with the error and MERGE stay open. Same in run, compiled, Java; rows, tests, guide.

## Log

## Time

## Result

## Notes for others
