---
id: T1065
title: Start bytes of EXTERNAL records are a point
short: EXTERNAL 初值未定义
state: running
priority: high
size: S
estimate_h: 2
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-external-start
branch: t1065-external-start
depends: [T1034]
claims: [crates/cobaltite-runtime (external), crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

HRLHLHPDF40R says the start value of an EXTERNAL record is undefined; run gives bytes 0 without a word. Register a point: raised when such an item is read before anything was stored in it, if that can be told; unguaranteed gives today's value.

## Log

## Time

- 2026-12-29 10:45 → (open) grammar-engineer

## Result

## Notes for others
