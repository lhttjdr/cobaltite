---
id: T0982
title: GnuCOBOL: PERFORMs left by GO TO stay active
short: GnuCOBOL：用 GO TO 离开的 PERFORM
state: dropped
priority: medium
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: [T0927]
claims: [crates/cobaltite-rules/rules (GC), design/cases/control-flow.tsv]
progress: 0
batch: 294
---

## Brief

cobc 3.2 keeps PERFORMs left by GO TO active by default and with -std=mf; we end them when repeated (URR058, run.performs-left of GC, evidence open). Measure with every -std, set the values, rows and tests.

## Log

## Time

## Result

## Notes for others
- 2026-12-29 11:13 pm: dropped, duplicate of T0935.
