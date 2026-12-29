---
id: T0016
title: "GnuCOBOL NUMERIC SIGN: only TRAILING SEPARATE"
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
  - crates/cobaltite-grammars/kg/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

todo.md "Versions of dialects" 6: cobc 3.2 takes only `NUMERIC SIGN TRAILING SEPARATE` (also -std=mf, measured 2026-12-17), but the grammar takes LEADING and no SEPARATE for GnuCOBOL too. Fix for GC with a test citing the measurement.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: goes on inside T0022 (backlog check): tried: cobc refuses LEADING, LEADING SEPARATE and TRAILING without SEPARATE; run --dialect GC takes all three
