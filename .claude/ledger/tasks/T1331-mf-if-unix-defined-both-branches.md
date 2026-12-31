---
id: T1331
title: Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given
short: MF：>>IF __unix DEFINED 两个分支都执行，且不提示
state: doing
priority: high
size: S
estimate_h: 1.5
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1323
branch: t1323
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by T1178, on main: with MF and no platform given, run executes both branches and check says nothing. platform_condition in crates/cobaltite-semantics/src/build.rs looks only at $ directives. Look at every form (>>IF, >>EVALUATE, ELSE) and every name of the platform; run, compiled, Java, check, graph.

## Log

## Time

- 2026-12-31 21:17 → (open) task-investigator (both tasks together)

## Result

## Notes for others
