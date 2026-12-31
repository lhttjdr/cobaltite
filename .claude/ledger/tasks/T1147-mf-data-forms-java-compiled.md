---
id: T1147
title: Data descriptions valid in run, refused compiled or in Java (STR-088, 134, 201, DAT-284, 310 and rows without an owner)
short: 数据描述：编译版与 Java 仍拒绝
state: todo
priority: medium
size: S
estimate_h: 4
owner: java-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
kind: code
phases: [study, design, code, unit]
---

## Brief

studies/T1108.md: rows that fail only compiled or in Java. Also judge the rows it names as without an owner: STR-003, DAT-328, 355, 429, 269, 270, 311, 277, 312, 313. design/program-structure.md:50 is stale on currency strings in Java.

## Log

## Time

## Result

## Notes for others
- 2026-12-30 04:28 pm: takes over a line of found.md: C | 2026-12-29 | Java | CALLS-433 to 474 refused and told | see the rows | T0883 | 1 | told or another dialect; nobody works at the place now
- 2026-12-30 04:28 pm: takes over a line of found.md: C (none silent: each stops with status 3 and its reason) | 2026-12-29 | Java, `library_text_cases.txt` mlt-048, mlt-069-item, mlt-073 | a CALL of a library routine by an item or by its number, and CBL_OR beyond a LINKAGE item, run in run and compiled and are refused in Java at the CALL | see the rows | T1115 (three_ways over the case files) | 1 | told or another dialect; nobody works at the place now
