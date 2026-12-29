---
id: T1081
title: STRING whose sender overlaps the target takes bytes that were already changed (MF, NUM-422)
short: MF：STRING 源与目标重叠时结果错
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [[T1045]]
claims: [[crates/cobaltite-interp]]
progress: 0
batch: 295
---

## Brief

Row NUM-422 of design/cases/rules-to-code.tsv (branch t0997-mf-research), HRLHLHPDFC07: STRING x(1:4) INTO x(2:7) gives aaaaafgh, we give aabcdfgh. Run, compiled, Java; per dialect as the rows say. Do it with T1045.

## Log

## Time

## Result

## Notes for others
