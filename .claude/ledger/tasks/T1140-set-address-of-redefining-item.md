---
id: T1140
title: SET ADDRESS OF an item of LINKAGE that has REDEFINES (IBM, Micro Focus)
short: SET ADDRESS OF 带 REDEFINES 的项
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0886]
claims: []
progress: 0
batch: 298
---

## Brief

Valid by Enterprise COBOL 6.4 LR p. 443 (any level 01 or 77 of LINKAGE) and Micro Focus HRLHLHPDFC03 formats 3 and 4, refused in every dialect at crates/cobaltite-ir/src/pointers.rs:193 (row CALLS-1145). Taken out of T0886, whose mapping Based.records it builds on. Rows: B (REDEFINES A) the parameter; A the parameter; both; two redefining parameters; neither; ALLOCATE B; BY REFERENCE ADDRESS OF B; run, compiled, Java, graph; GnuCOBOL measured. With only B set A stays refused for IBM (p. 264). See review 4 in tasks/T0886, point 1. Loops of README, Stages.

## Log

## Time

## Result

## Notes for others
