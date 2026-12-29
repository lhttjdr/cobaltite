---
id: T1139
title: Lint and graph follow storage given away (CALL, PERFORM, INVOKE, ADDRESS OF) exactly
short: 分析：交出去的存储跟踪到底
state: planned
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: [T1017]
claims: []
progress: 0
batch: 298
---

## Brief

Taken out of T1017. Lint (DAT001 to 003, DAT010) and the graph shall know exactly which items a program can reach behind an item that is given away: by CALL, PERFORM of a section with parameters, INVOKE and ADDRESS OF, each following each other, in all descriptions of the same storage, GLOBAL items, incremental analysis. Start: ~/.cobaltite/patches/batch297/t1017/design-on-join3.patch (rules 1 to 5, rows LKP-114 to 124, DFL-800 to 809) and the last review in tasks/T1017 (five points, INVOKE of an unknown class). T1017 has a careful simple rule in the meantime: remarks there say what is not known. Root task: one walk used by lint and graph. Loops of README, Stages.

A LINKAGE item longer than the one whose address it has reaches the neighbours without any part: belongs here too (from T1017, "not yet" in its design).

## Log

## Time

## Result

## Notes for others
