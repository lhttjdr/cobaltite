---
id: T0720
title: Pro*COBOL - host tables of RAW in PL/SQL blocks and CALL
state: dropped
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
depends: [T0686]
---

## Brief

Valid code refused: Table 6-1 (Pro*COBOL Programmer's Guide, 6-11) allows host tables of RAW; they are refused before the block runs (`done/T0526-*.md`, line 52). Run, compiled, Java, with Oracle tests.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
- Dropped: done by T0656 (host tables of RAW, VARRAW and LONG VARRAW run; read in sql.md 229 and to_database.rs 273).
