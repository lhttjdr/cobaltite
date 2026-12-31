---
id: T1386
title: Tool: precheck and tests-for give the changed case ids to every table; a table without one of them ends red
short: 工具：precheck 把用例编号发给没有它们的表，误报红
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1386
branch: t1386
depends: []
claims: [tools/dev/precheck.sh, tools/dev/tests-for.py, apps/cobaltite-cli/tests/selection/mod.rs]
progress: 0
batch: -
---

## Brief

Met by T1150 and T1135 (2026-12-31, 2027-01-01). tests-for.py:627, apps/cobaltite-cli/tests/selection/mod.rs:49. Wanted: each table gets only ids it has; an id which no table has stays an error.

## Log

## Time

## Result

## Notes for others
