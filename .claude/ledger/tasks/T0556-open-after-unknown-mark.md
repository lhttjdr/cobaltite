---
id: T0556
title: "Pro*COBOL: a file OPEN ends with 'storage not known' after a USQ035/USQ076 mark the program never reads"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0532
claims: crates/cobaltite-interp unknown::places (OPEN and other file statements), Java equivalent
---

## Brief

From the T0532 re-review (Log of tasks/T0532-sqlerrd5-parse-offset.md). This refuses valid code, so it is high.

- unknown::places gives None for OPEN, so any not-known mark (USQ035 ORACA text, USQ076 SQLERRD(5)) ends the program at a file OPEN.
- Example: CONNECT, then OPEN of a file, then a SELECT, and only then a read of SQLERRD(5). The program never reads the unknown value before the OPEN, yet it ends there.
- This is older than T0532 (USQ035 has it).

Fix: a file statement must not end the program unless it actually reads or writes the unknown storage. Give OPEN, CLOSE, READ, WRITE and the other file statements their places, at the source.

Done means:
- Tests: the example runs; a program that does read the unknown value still ends where it reads it.
- Run and Java behave the same, or Java refuses before running.
- Remove the doc line T0532 adds about this, in en/zh/ja.
- 0 warnings; commit only green.

## Time

## Log

## Result

## Notes for others
- 2026-12-25 18:51 pm: created from the T0532 re-review.
