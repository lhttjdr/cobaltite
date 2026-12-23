---
id: T0344
title: "Java: DATE and BINARY_* from a cursor variable into character hosts differ silently from Rust (no defines on ref cursors) — refuse or define"
owner: java-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: [T0332, T0337]
claims: [crates/cobaltite-java runtime CobolDatabase.java (ref cursor cells), oracle tests]
evidence: T0332 review (tasks/T0332-picn-cursor-variables.md Log): CobolDatabase.java:1216-1219 applies no defines to ref cursors, getString gives driver format (26-12-23) vs Rust VARCHAR2 define with NLS format (2026-12-23 00:00:00); BINARY_* Float.toString vs Oracle text (unchecked)
updated: 2026-12-23
---

## Brief

A DATE (and likely BINARY_FLOAT/DOUBLE) fetched from a cursor variable into PIC X gives different text in Java and Rust, silently. Make Java equal (convert as Rust does, if exact) or refuse at the first FETCH of a cursor variable, reusing the metadata loop of variableNationals. PIC X test programs run, compiled, Java; REFUSED lists; docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0332 review finding 1.

## Result

## Notes for others
- 2026-12-23 17:17 pm: dispatched from main 46873e273; box down: code+tests now, test at next batched box.
