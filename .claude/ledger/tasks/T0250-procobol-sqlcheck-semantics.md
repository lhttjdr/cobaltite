---
id: T0250
title: "Pro*COBOL SQLCHECK=SEMANTICS name checks, PL/SQL under SYNTAX, option value checks"
owner: procobol-engineer
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: M
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0250-procobol-sqlcheck
branch: t0250-procobol-sqlcheck
depends: [T0248]
claims: [Pro*COBOL option parsing, SQLCHECK handling, docs/input.md]
evidence: [Pro*COBOL 19c SQLCHECK, RELEASE_CURSOR, HOLD_CURSOR, MAXLITERAL option pages]
commits: []
updated: 2026-12-23 06:49
started: 2026-12-23 06:49
---

## Brief

From T0245 (P5/P6): SQLCHECK=SEMANTICS does not check table and column names against the database or description; a PL/SQL block under SQLCHECK=SYNTAX is not refused; values of RELEASE_CURSOR, HOLD_CURSOR and MAXLITERAL are not checked. Fix per the 19c option pages, with tests naming them. Start after T0248 (shared option parsing).

## Time
- 2026-12-23 06:49 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0245 Result.
- 2026-12-23 06:49 procobol-engineer: started; read T0245 P5/P6, T0248 Result.

## Result

## Notes for others
- 2026-12-23 06:48 pm: dispatched from main 626fdc19d.
- 2026-12-23 06:54 pm: raised to high.
