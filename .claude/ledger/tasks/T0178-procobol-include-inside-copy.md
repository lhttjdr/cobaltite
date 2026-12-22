---
id: T0178
title: Pro*COBOL: EXEC SQL INCLUDE inside a COBOL COPY member is expanded by Cobaltite, though Pro*COBOL never sees it
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0176]
claims:
evidence: [tasks/T0176-procobol-line-rules-include.md Result/Open; Pro*COBOL Programmer's Guide GUID-0499C071 (COPY members are not processed by the precompiler), GUID-807D6563 (INCLUDE)]
commits: []
updated: 2026-12-22
---

## Brief

Found by T0176 (pre-existing): an `EXEC SQL INCLUDE` written inside a COBOL COPY member is expanded by Cobaltite and its lines are not checked, while Pro*COBOL processes COPY members only at COBOL compile time, after precompilation, so it never sees the INCLUDE (and the EXEC SQL would reach the COBOL compiler unprecompiled). First confirm with the Programmer's Guide (each version in reference/) what happens to EXEC SQL in a COPY member; then refuse it with that page, or execute exactly. Edge inputs: EXEC SQL INCLUDE in COPY, other EXEC SQL in COPY, COPY inside INCLUDE (allowed), nested, COBSQL (MF) where the rules may differ.

## Time

## Log

## Result

## Notes for others
