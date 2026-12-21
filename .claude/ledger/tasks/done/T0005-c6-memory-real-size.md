---
id: T0005
title: "C6: measure parser memory on a program of real size"
owner: grammar-engineer
state: dropped
priority: medium
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-parser/examples/**
  - crates/cobaltite-core/**
evidence: []
commits: []
updated: 2026-12-22 00:48
---

## Brief

todo.md "Feedback … C6": after steps 1–4 the peak is 537 MB for 200 copies of one copybook. Next: measure the peak on a program of the size of the feedback project's programs (heaptrack, release, `check --preprocess`). Go on only if that does not fit; the largest part left is the tokens of the lines (`subtoken`, `from_parts`). Record the numbers.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

- 2026-12-22 00:48 pm: dropped: absorbed into T0113 (measurement of the AI edit loop includes parser memory at real size)

## Result

## Notes for others
