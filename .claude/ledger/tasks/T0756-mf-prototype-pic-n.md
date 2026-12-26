---
id: T0756
title: Micro Focus - PIC N parameters in the check of a CALL against its prototype (refused as UCA034, PIC G is taken)
state: running
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
depends: [T0736]
---

## Brief

Valid code refused: PIC N is DBCS by default (HRCDRHCDIR8A) and should be checked as PIC G is; national items (NCHAR"NATIONAL", NSYMBOL) by their own page, if one settles them. With run, compiled and Java tests, and the national test missing in T0736.

## Time

- 2026-12-26 20:04 → (open) runtime-engineer

## Log

- 2026-12-26 20:04 pm: created from the report of T0736.

## Result
