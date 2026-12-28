---
id: T1010
title: Graph - five reads and writes lost without unknown (EXECUTE USING, ADDRESS OF as receiver, called again, two parameters with one storage)
short: 图：5 处读写遗漏未提示
state: running
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t1010-graph-losses
branch: t1010-graph-losses
depends: [T0879]
claims: [crates/cobaltite-graph/src/{address,again,shared,data}.rs, crates/cobaltite-semantics/src/embedded.rs]
progress: 0
batch: 294
---

## Brief

Findings 1 to 6 of the second review of T0879 (tasks/T0879, last review section), each with its input and page. A row and a flow_trace program for each; take every other statement out of the program and see that it is still told. Then the zh term 宿主变量.

## Log

## Time

- 2026-12-29 07:12 → (open) runtime-engineer

## Result

## Notes for others
