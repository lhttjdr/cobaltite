---
id: T1032
title: Micro Focus: C::N, a STATIC item named by its class, is not defined for check and has no uses
short: MF：C::N 静态项 check 误报
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1032-static-item
branch: t1032-static-item
depends: [T1026]
claims: [crates/cobaltite-semantics, crates/cobaltite-graph]
progress: 0
batch: 294
---

## Brief

Found by T1026 (DFL-540): check calls C::N not defined and the graph has no USES; SET TYPE C::N gives false messages that names are not defined. Page first (static members, REPOSITORY, TYPE), rows, then code; run and Java too.

## Log

## Time

- 2026-12-29 07:54 → (open) runtime-engineer

## Result

## Notes for others
