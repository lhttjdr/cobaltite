---
id: T0338
title: "Graph export: two programs with one PROGRAM-ID in a project get program:NAME@path ids, as graph-export.md#ids says (today they collide)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0338-program-ids
branch: t0338-program-ids
depends: [T0002]
claims: [crates/cobaltite-graph, apps/cobaltite-cli/tests/graph*, docs/graph-export.md]
evidence: docs/graph-export.md#ids; T0002 Result (found by analyzing 8,920 test programs)
updated: 2026-12-23
---

## Brief

The AI indexer keys on vertex ids. graph-export.md#ids promises program:NAME@path when two programs in one project share a PROGRAM-ID; nothing writes it, so ids collide. Implement it (incremental keys and changed/removed lists must stay right), with tests; docs en/zh/ja; remove the todo item.

## Time

## Log

- 2026-12-23 pm: created from T0002 Open.

## Result

## Notes for others
- 2026-12-23 14:55 pm: dispatched from t0002-analyze-test-sources d851b2859.
