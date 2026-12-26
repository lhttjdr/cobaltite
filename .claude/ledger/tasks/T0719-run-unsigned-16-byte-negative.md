---
id: T0719
title: run gives a negative number for unsigned binary items of 16 bytes
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
depends: []
---

## Brief

Wrong result without a message. Found while T0650 was reviewed (`done/T0650-*.md`, line 133): an unsigned binary item of 16 bytes with the top bit set is a negative number in `run`. Compute it right or end the run with a message, in run, compiled and Java alike; correct the docs, which say the interpreter has no room. Check first that it still happens.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
