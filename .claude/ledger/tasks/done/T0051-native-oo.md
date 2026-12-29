---
id: T0051
title: "Native compilation: object-oriented COBOL"
owner: runtime-engineer
state: merged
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
  - crates/cobaltite-llvm/**
  - crates/cobaltite-native/**
evidence: []
commits: []
updated: 2026-12-30 04:24
---

## Brief

todo.md "Compile programs": OO COBOL in progress (native OO of Micro Focus, as far as `cobaltite run` executes it).

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-30 04:24 pm: done already, found by the backlog check (studies/backlog-1.tsv): apps/cobaltite-cli/tests/compile.rs:220 compiled_programs_do_what_run_does with *-mf.cbl cases which have CLASS-ID or INVOKE (97 of 581 files match). Native OO of Micro Focus is compiled; only the OO of IBM is refused (cobaltite-llvm/src/emit.rs:886), which is not in the brief.
