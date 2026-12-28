---
id: T0940
title: Compiled programs differ from run: panic of CALL ON EXCEPTION, recursion, NULL argument, EXTERNAL file, EXEC without description
short: 编译版与运行不一致 6 项
state: running
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
depends: [T0887]
claims: []
progress: 0
---

## Brief

Defects 28 to 33 of the list "## Defects" in `tasks/T0887-*.md` (programs, dialect, both outputs; the number after # finds the program). 28 first: `CALL` of a missing program with ON EXCEPTION aborts (native/src/described.rs:450) and is easy to reach.

Done: each has a row in the case table of its area (form: design/README.md) with a program run in every way that supports it; the line of T0887's list of known differences is removed with each correction; docs in en, zh and ja where they say otherwise.

## Time

## Log

## Result

## Notes for others

## Added (pm, 2026-12-29 07:09)
From T0884, by reading: GnuCOBOL dialects, a program known only from the input description, CALL ... RETURNING T(I) where the call changes I: compiled programs find the element before the CALL, run after it. Measure cobc, then one of the two.
