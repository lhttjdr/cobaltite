---
id: T0858
title: Micro Focus - EXIT PROGRAM GIVING of a qualified name (FB OF FR) does not parse
state: running
worktree: ../koopa-rs-t0858-exit-giving-qualified
branch: t0858-exit-giving-qualified
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
depends: [T0707]
claims: [Cobol.kg exitStatement and returningPhrase, their tests]
---

## Brief

`EXIT PROGRAM GIVING FB OF FR` does not parse with MF:VC-2.3-U2, while `GOBACK GIVING FB OF FR` does (seen by the Java agent of T0707; cause not looked into). Start: Cobol.kg:6448 (exitStatement, exitGiving) and :6474 (returningPhrase). First check in the Micro Focus manual what may follow GIVING of EXIT PROGRAM; a test names the page. If valid: fix, and run it with run and Java. Grammar change: golden full.

## Time

## Log

- 2026-12-28 22:21 pm: created from the report on T0707 (Java).

## Result
