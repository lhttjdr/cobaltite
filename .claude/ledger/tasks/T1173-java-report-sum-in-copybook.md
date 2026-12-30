---
id: T1173
title: Java: SUM of a report whose RD is in a copybook is 0
short: Java：RD 在 COPY 里时合计为 0
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1173-java-report-copy
branch: t1173-java-report-copy
depends: [T1172]
claims: []
progress: 30
batch: 299
---

## Brief

crates/cobaltite-java/src/reports.rs:262 looks for what GENERATE adds only in the file of the statement; run and compiled are right (HRLHLHRWRI10, ED 2.1 en). REPORT-068. Rule: where Java asks for the file of a statement or an item, search every such place of crates/cobaltite-java (USE, SUM, CONTROL, groups, EXEC, SORT procedures) with the item, the statement or both in a copybook.

## Log
- 2026-12-30 09:16 runtime-engineer: started; points, reports.rs of java and ir read. Rule: what GENERATE adds is at entries of the REPORT SECTION of the program, by their place with the chain of COPY

## Time
- 2026-12-30 09:39 → (open) runtime-engineer

## Result

## Notes for others
