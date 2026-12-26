---
id: T0681
title: Micro Focus - call convention 1024 through a prototype (piece E)
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
depends: [T0679]
---

## Brief

Piece E: lifts the refusal of T0595 where a prototype gives the nonnumeric RETURNING item (sjz1742952238557). First settle which kind of prototype the page means.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-26 20:04 → (open) runtime-engineer

## Log
- 2026-12-26 19:18 pm: test wanted here too: a prototype with an object reference after RETURNING, under both conventions (gap named by the final review of T0663).

- 2026-12-26 12:42 pm: created from the split of T0657.
