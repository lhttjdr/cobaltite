---
id: T0028
title: "Nested SQL parse speed: balancers past limiters / one %balancing"
owner: grammar-engineer
state: todo
priority: low
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-grammars/kg/SQL.kg
  - crates/cobaltite-core/**
evidence: []
commits: []
updated: 2026-12-22 00:13
kind: code
phases: [study, design, code, unit]
---

## Brief

Blocked: two user decisions (board): should balancers look past other levels' limiters; should SQL.kg have one %balancing per statement. Both may change trees against Koopa; every golden/digest difference must be explained.
todo.md "Speed of parsing": 117 µs/line at one level to 658 at six.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md; blocked: two user decisions (board): should balancers look past other levels' limiters; should SQL.kg have one %balancing per statement. Both may change trees against Koopa; every golden/digest difference must be explained.

- 2026-12-22 00:13 pm: unblocked by the user (2026-12-22, relayed): try both ideas (balancers past the limiters of other levels; one %balancing per statement in SQL.kg) on a branch; adopt only if golden full shows no tree difference against Koopa or every difference is explained; otherwise keep the current behaviour. Low priority.

## Result

## Notes for others
