---
id: T1331
title: Micro Focus: >>IF __unix DEFINED leaves both branches in when no platform is given
short: MF：>>IF __unix DEFINED 两个分支都执行，且不提示
state: todo
priority: high
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by T1178, on main: with MF and no platform given, run executes both branches and check says nothing. platform_condition in crates/cobaltite-semantics/src/build.rs looks only at $ directives. Look at every form (>>IF, >>EVALUATE, ELSE) and every name of the platform; run, compiled, Java, check, graph.

## Log

## Time

## Result

## Notes for others
