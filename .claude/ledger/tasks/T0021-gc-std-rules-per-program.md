---
id: T0021
title: "GnuCOBOL -std=cobol85/acu/rm/gcos: check unknown rules only where needed"
owner: runtime-engineer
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
  - crates/cobaltite-ir/**
  - crates/cobaltite-rules/**
evidence: []
commits: []
updated: 2026-12-21
kind: code
phases: [study, design, code, unit]
---

## Brief

todo.md "Record layouts of GnuCOBOL": only GC+MVS executes. Check the unmeasured rules in cobaltite-ir only where a program needs them, so GC+COBOL85, GC+ACU, GC+RM and GC+GCOS can execute more (the rules per -std are listed there). Screens with these -std values were not looked into (later).

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
