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

- 2027-01-01 01:43 runtime-engineer: cause: a shared helper (`all_ways` reads call_cases.txt too) and a row which names several tests give one list to all; and a cell `compile.rs::…[x.cbl]` gave the id of the row, not x. Plan: the table decides at run time; precheck asks that each id ran somewhere.

## Time

- 2027-01-01 01:43 → (open) runtime-engineer

## Result

## Notes for others
