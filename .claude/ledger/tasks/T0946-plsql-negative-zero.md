---
id: T0946
title: PL/SQL interpreter - Oracle has no negative zero in BINARY_DOUBLE arithmetic
short: PL/SQL 负零
state: running
priority: medium
size: S
estimate_h: 0.5
owner: procobol-engineer
depends: [T0938]
claims: []
progress: 0
---

## Brief

In Oracle `1 / z` is Inf when z is -0; our plain arithmetic of binary numbers probably gives -Inf (by reading the code in T0938, not run). Measure on Oracle Database Free, correct, test, evidence in docs/evidence/plsql.md.

## Time

- 2026-12-29 03:52 → (open) runtime-engineer

## Log

## Result

## Notes for others
- 2026-12-29 03:52 pm: done with T0938 if its author reports it; else stays.
