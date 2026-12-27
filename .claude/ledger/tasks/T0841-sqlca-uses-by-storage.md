---
id: T0841
title: Embedded SQL - uses of SQLERRD, SQLERRM, the ORACA, and of SQLSTATE outside Pro*COBOL, are found by name only (88-levels, items below, REDEFINES are missed)
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: [T0824]
claims: [cobaltite-ir/src/sql.rs]
commits: []
---

## Brief

From T0824: the rule that stops a program which looks at a value the run cannot give works by storage for SQLSTATE and SQLWARN under Pro*COBOL only. The same for the other fields and for OpenESQL and the other SQL systems; a stale value must not be read in silence. Tests in run, compile and Java.

## Time

## Log

- 2026-12-27 14:45 pm: created.

## Result

## Notes for others
