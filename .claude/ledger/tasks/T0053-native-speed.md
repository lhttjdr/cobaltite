---
id: T0053
title: "Native speed: division and PERFORM in the code"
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
  - crates/cobaltite-llvm/**
evidence: []
commits: []
updated: 2026-12-21
kind: code
phases: [study, design, code, unit]
---

## Brief

todo.md "Compile programs": division by anything but a constant, and all division where the rules do not limit quotient decimals (GnuCOBOL, Micro Focus), still go through the runtime, as does PERFORM.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
