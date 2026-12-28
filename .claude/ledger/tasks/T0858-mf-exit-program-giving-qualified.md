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
progress: 50
started: 2026-12-29 00:01
depends: [T0707]
claims: [Cobol.kg exitStatement and returningPhrase, their tests]
---

## Brief

`EXIT PROGRAM GIVING FB OF FR` does not parse with MF:VC-2.3-U2, while `GOBACK GIVING FB OF FR` does (seen by the Java agent of T0707; cause not looked into). Start: Cobol.kg:6448 (exitStatement, exitGiving) and :6474 (returningPhrase). First check in the Micro Focus manual what may follow GIVING of EXIT PROGRAM; a test names the page. If valid: fix, and run it with run and Java. Grammar change: golden full.

## Time

- 2026-12-29 00:01 → (open) grammar-engineer

## Log

- 2026-12-28 22:21 pm: created from the report on T0707 (Java).
- 2026-12-29 00:03 grammar-engineer: cause: returningPhrase tried `integer` first, whose integerConstant takes any name, so OF, (subscript) and (1:4) stayed unread. HRLHLHPDF907/HRLHLHPDF911IMG: identifier-1, ADDRESS OF identifier-2 or integer-1, same as GOBACK. Fixed the order (also the ACU form without GIVING, and GC, whose cobc 3.2 takes them); tests written, running. Progress by steps of the brief (fix 1/2, tests and golden left).

## Result
