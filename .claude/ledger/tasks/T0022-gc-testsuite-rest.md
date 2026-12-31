---
id: T0022
title: "GnuCOBOL test suite: what is still reported"
owner: grammar-engineer
state: todo
priority: low
size:
estimate_h:
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - crates/cobaltite-grammars/**
  - crates/cobaltite-cobol/**
evidence: []
commits: []
updated: 2026-12-21
kind: code
phases: [study, design, code, unit]
---

## Brief

todo.md "Data of GnuCOBOL's test suite": @OPTIONS of Fujitsu with -std=default; CONTROL DIVISION of GCOS (10 programs); COBOLX format; ACUCOBOL graphical controls; redundant/optional periods, commas, semicolons (syn_misc.at); `-freserved="XX*=…"` aliases; REMOVE (cobc crashes); a second directive on the line inside an uncompiled >>IF branch; lowercase currency symbol in a picture (cobc refuses, GC takes it). Measure with cobc; one commit per item.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: takes over T0012 (tasks/done/T0012-gnucobol-unreserved-words.md): Accepts one form more than cobc; no wrong result.
- 2026-12-30 04:24 pm: takes over T0016 (tasks/done/T0016-gc-numeric-sign.md): Gap still there, half an hour with the other cobc differences.
- 2026-12-30 04:24 pm: takes over T0474 (tasks/done/T0474-gc-testsuite-data.md): Same list as T0022, which names both items too.
