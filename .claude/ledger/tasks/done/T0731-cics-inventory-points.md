---
id: T0731
title: UB module: CICS (UCI), 52 refusals without a registered point
state: dropped
priority: medium
owner: runtime-engineer
size: L
estimate_h: 2.5
actual_min: 0
progress: 0
depends: []
---

## Brief

`docs/unspecified-inventory.tsv`, rows UCI: 52 say only "refused", and no task holds them (the other groups have T0366, T0367, T0369, T0370, T0379). As in those tasks: evidence, class, code, default refuse, a test at each place.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
- Dropped: all 52 are registered points already; only the status column of docs/unspecified-inventory.tsv still says refused (goes to T0718).
