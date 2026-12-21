---
id: T0164
title: "graph --level control skips computing REACHES (no format change)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0164-level-control
branch: t0164-level-control
depends: [T0145]
claims: [crates/cobaltite-graph (level handling), apps/cobaltite-cli graph tests, docs/{,zh/,ja/}performance.md]
evidence: [tasks/T0156-reaches-output-format.md Result step 1: 10k 7.45 s / 4.8 GB -> ~3.6 s / 1.8 GB]
commits: []
updated: 2026-12-22
---

## Brief

With `--level control`, REACHES are computed and then filtered; skip computing them. Output of every level must stay byte-identical (tests); measure before/after at 3k/10k; performance.md en/zh/ja.

## Time

## Log

- 2026-12-22 pm: created from T0156 step 1

## Result

## Notes for others
- 2026-12-22 PM: user decision "改新格式，先做 --level control 那一步": dispatched from origin/main 2d5801fae.
