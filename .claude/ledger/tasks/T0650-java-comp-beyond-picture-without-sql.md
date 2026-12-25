---
id: T0650
title: Java - COMP filled beyond its PICTURE without SQL gives a wrong number
state: planned
priority: high
owner: java-engineer
size: M
estimate_h: 1
depends: [T0649]
---

## Brief

COMP that gets more than its PICTURE without SQL (REDEFINES, group MOVE, a file record, LINKAGE) is wrong in Java: 4294967295 in 9(9) COMP becomes -1. Read only, not measured. High because the wrong result is silent.

- Same class: INSPECT TALLYING into a full S9(9) COMP-5 (T0649, Notes for others).
- First compare with run in a cross-check test. Then prefer the narrow fix: widen only items whose bytes can be filled otherwise (redefined, in a group that is moved or read, linkage), not every COMP; report how many expected Java outputs change.
- Micro Focus and IBM rules; tests name the TRUNC pages (HRCDRHCDIR73).

## Log

- 2026-12-26 09:22 pm: created from T0649 (Notes). Not in batch 280.
- 2026-12-26 09:26 pm: from the review of T0649, add here: 9(5) to 9(9) COMP as a long at USQ097=unguaranteed is refused as STRING/UNSTRING POINTER (strings.rs:107) and in GO TO DEPENDING ON (statements.rs:1583); support or test and document. Check CALL between programs translated in separate runs with different USQ097 levels.
