---
id: T0023
title: "CALL ... USING NULL without BY VALUE: which dialects, what is passed"
owner: procobol-engineer
state: running
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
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
  - docs/evidence.md
evidence: []
commits: []
updated: 2026-12-21
---

## Brief

todo.md "Calls": `CALL "SQLROWIDGET" USING NULL rowid` (Pro*COBOL Guide 10.2, 4-27) is refused (passed_pointer in crates/cobaltite-ir/src/calls.rs). Find which dialects allow NULL without BY VALUE and what the callee gets (null address or address of a null pointer). The IBM and Micro Focus CALL pages are not here: find them. Then hand over to runtime-engineer.

## Time

## Log

- 2026-12-21 pm: entered from docs/todo.md

## Result

## Notes for others
- 2026-12-23 06:54 pm: raised to high.
- 2026-12-23 06:54 pm: dispatched from main 626fdc19d.
