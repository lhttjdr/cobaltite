---
id: T0250
title: "Pro*COBOL SQLCHECK=SEMANTICS name checks, PL/SQL under SYNTAX, option value checks"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0250-procobol-sqlcheck
branch: t0250-procobol-sqlcheck
depends: [T0248]
claims: [Pro*COBOL option parsing, SQLCHECK handling, docs/input.md]
evidence: [Pro*COBOL 19c SQLCHECK, RELEASE_CURSOR, HOLD_CURSOR, MAXLITERAL option pages]
commits: []
updated: 2026-12-23 03:08
---

## Brief

From T0245 (P5/P6): SQLCHECK=SEMANTICS does not check table and column names against the database or description; a PL/SQL block under SQLCHECK=SYNTAX is not refused; values of RELEASE_CURSOR, HOLD_CURSOR and MAXLITERAL are not checked. Fix per the 19c option pages, with tests naming them. Start after T0248 (shared option parsing).

## Time

## Log

- 2026-12-23 pm: created from T0245 Result.

## Result

## Notes for others
