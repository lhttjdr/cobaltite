---
id: T0349
title: "Micro Focus PIC U (MF>=21): correct the IBM-only refusal and docs; refuse with the MF pages until executed (T0336 design)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0349-mf-pic-u
branch: t0349-mf-pic-u
depends: [T0346]
claims: [crates/cobaltite-ir/src/national.rs, docs/compatibility.md]
evidence: tasks/T0346-mf-pic-u-research.md (Result, Notes for others)
updated: 2026-12-23
---

## Brief

T0346 found MF has PIC U from Visual COBOL / ED 6.0 (MF"21"), DISPLAY-PICU from 8.0, U functions on alphanumeric UTF-8 from 2.2U2 (level 18). Fix the `utf8_refused` message in crates/cobaltite-ir/src/national.rs (no longer "IBM only"), docs/compatibility.md en/zh/ja (~1294-1295, ~4690 DISPLAY-PICU, PIC U version row) with the MF pages. Keep refusing execution (until the T0336 steps run) but with a correct MF message and tests naming the pages listed in T0346 Open. Whether the U functions on alphanumeric data are executed is T0336 S3.

## Time

## Log

- 2026-12-23 pm: created from T0346 Needs.

## Result

## Notes for others
