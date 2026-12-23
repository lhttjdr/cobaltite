---
id: T0347
title: "DYNAMIC LENGTH on PIC X: check whether it is silently ignored; refuse or execute"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0347-dynamic-length
branch: t0347-dynamic-length
depends: []
claims: [crates/cobaltite-semantics, crates/cobaltite-ir]
evidence: tasks/T0336-ibm-pic-u.md (Notes for others)
updated: 2026-12-23
---

## Brief

T0336's design noticed that DYNAMIC LENGTH looks silently ignored for PIC X (IBM Enterprise COBOL 6.3+ LR). Confirm by a test; if ignored, refuse it with the LR page (executing it is a separate task), test naming the page, docs en/zh/ja, compatibility row.

## Time

## Log

- 2026-12-23 pm: created from T0336 Notes for others.

## Result

## Notes for others
