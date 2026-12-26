---
id: T0784
title: Pro*COBOL - Java's refusal of a NULL element beside a handler, and FETCH without INTO - rest of the review of T0752/T0769
state: planned
priority: high
owner: procobol-engineer
size: S
estimate_h: 1.2
progress: 0
depends: [T0752, T0769]
claims: [CobolDatabase.java (handled), sql.rs FETCH without INTO, docs translation/java.md]
commits: []
---

## Brief

Findings 1 to 5 of the review of 51d8efcdb (section Review in T0752 and T0769):

1. `CobolDatabase.java:4551` looks for the word EXCEPTION: a declaration `E EXCEPTION;` without a handler is refused too, with a misleading message. Ask for a handler.
2. The refusal is tested with CHARF only: add RAW, VARCHAR2 and number tables (not refused, as the docs say).
3. FETCH without INTO on a cursor with no rows says "has rows" (`sql.rs:3571`, `CobolSql.java:7418`): settle NOT FOUND or a right message from the manual; test; the docs name the refusal.
4. `docs/translation/java.md` (en, zh, ja): list hosttab and rowidget-delete among the expectations which differ.

## Time

## Log

- 2026-12-27 02:48 pm: created from the review of batch 283.

## Result

## Notes for others
