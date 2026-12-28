---
id: T1043
title: Micro Focus classes: STATIC on an item of the OBJECT paragraph is ignored without a word, each object has its own
short: MF 类：OBJECT 段中的 STATIC
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1038]
claims: [crates/cobaltite-semantics, crates/cobaltite-interp]
progress: 0
batch: 294
---

## Brief

run ignores STATIC on an item in the WORKING-STORAGE of the OBJECT paragraph: each object has its own copy (seen with the old binary). Search the pages of all editions (STATIC clause, class data, samples) for what it means there: shared, or refused; the page read so far does not show STATIC there. Then rows, code for run, compile and Java, graph, guide. A silent wrong result if it means shared.

## Log

## Time

- 2026-12-29 08:50 start (search and case table)

## Result

## Notes for others
