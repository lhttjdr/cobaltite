---
id: T0049
title: "GnuCOBOL: MOVE of non-digit DISPLAY numbers as cobc does"
owner: runtime-engineer
state: planned
priority: medium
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
  - crates/cobaltite-rules/src/run.rs
  - crates/cobaltite-runtime/**
  - crates/cobaltite-java/**
evidence: []
commits: []
updated: 2026-12-21
---

## Brief

todo.md "Execute more of COBOL": cobc 3.2 copies the characters by the point, space → zero ('12A' → 012A / 2A; ' 1 ' → 0010; trailing sign kept or 0; separate sign '-' only for '-'), measured with all -std values. Needs a rule of its own, in the interpreter and in Java (cross-check). Measure with cobc only, never read libcob.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
