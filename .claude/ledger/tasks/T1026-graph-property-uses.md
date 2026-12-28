---
id: T1026
title: Graph: uses through SELF::N, a subscripted object, and the statements of GETTER and SETTER
short: 图：属性读写遗漏与多报
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1026-graph-members
branch: t1026-graph-members
depends: [T1019]
claims: [crates/cobaltite-graph]
progress: 0
batch: 294
---

## Brief

Found by T1019: SELF::N has no USES, neither read nor write (DFL-524); MOVE 3 TO T(1)::E(2) reports a write of T also (DFL-525); the statements of GETTER and SETTER are only told, not in the flow. Correct all three; rows first.

## Log

## Time

- 2026-12-29 07:42 → (open) runtime-engineer

## Result

## Notes for others
