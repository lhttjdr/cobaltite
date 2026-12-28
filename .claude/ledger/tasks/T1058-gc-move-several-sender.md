---
id: T1058
title: GnuCOBOL - MOVE to several items reads a plain sender again for each
short: GC：多目标 MOVE 每次重读发送项
state: planned
priority: medium
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1030]
claims: [crates/cobaltite-interp (MOVE), crates/cobaltite-native]
progress: 0
batch: 294
---

## Brief

Found by T1030 (tasks/T1030-*.md, Found 1), measured with cobc 3.2: MOVE x TO b y with b within x reads a plain sender again for each item; run and compiled do not, Java does. CALLS-603 to 605 are defect rows. Make run and compiled follow the measurement for the GC dialects only, and empty the line of differences.tsv.

## Log

## Time

## Result

## Notes for others
