---
id: T0652
title: Graph SQL - tests for WITH in HAVING and CONNECT BY, and a real column INTERVAL
state: planned
priority: medium
owner: grammar-engineer
size: S
estimate_h: 0.2
depends: [T0633]
---

## Brief

From the re-review of 4995404c0; take it with the next graph or SQL grammar change.

- A nested WITH in HAVING and in CONNECT BY (sql_update.rs has WHERE, join ON and WITH UR only).
- `UPDATE T1 SET A = INTERVAL WHERE K = 1` gives `READS column:T1.INTERVAL`.

## Log
- 2026-12-26 09:59 pm: created.
