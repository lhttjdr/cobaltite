---
id: T0012
title: "GnuCOBOL: unreserved DISPLAY/ACCEPT words beyond 23 statements"
owner: grammar-engineer
state: dropped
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
  - crates/cobaltite-parser/tests/gnucobol_words.rs
  - crates/cobaltite-grammars/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

todo.md "Versions of dialects" 3: of the 22 words cobc 3.2 does not reserve, only AUTO differs (cobc refuses it as a CALL argument, not followed). Measured only in 23 statements; measure more places with cobc (e.g. after AT in ACCEPT) and follow AUTO in CALL.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0022 (backlog check): tried: cobc 3.2 "unexpected AUTO" at CALL ... USING AUTO, cobaltite check --dialect GC silent
