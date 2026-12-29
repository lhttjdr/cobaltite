---
id: T1082
title: GnuCOBOL: UNSTRING into an item that overlaps the sender (NUM-445)
short: GC：UNSTRING 源与目标重叠结果错
state: planned
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [[T1045]]
claims: [[crates/cobaltite-interp]]
progress: 0
batch: 295
---

## Brief

Row NUM-445 (measured with cobc 3.2): UNSTRING x DELIMITED BY 'c' INTO b y with b overlapping x gives y = b, we give defgh. All three ways.

## Log

## Time

## Result

## Notes for others
