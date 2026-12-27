---
id: T0855
title: Graph JSON tells why a copybook was not found or was refused
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
depends: [T0850]
---

## Brief

`cobaltite analyze … -o graph` shows a missing or refused copybook only as `copybook:?NAME`, without the reason, as the backend passes no preprocessing problems to the graph. The indexer reads this JSON: a refusal (such as UCB001, UCB006, UCB007) must be told there with code, message, file and line, and count in the incremental key as it does now. Source: tasks/T0850-mf-directives-mf-file.md, "Third review", point 3. Update docs of the JSON (en, zh, ja).

## Time

## Log

- 2026-12-27 pm: created from the third review of T0850.

## Result
