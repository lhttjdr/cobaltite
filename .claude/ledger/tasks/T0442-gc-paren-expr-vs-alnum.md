---
id: T0442
title: "GC dialects: accept (expression) compared with characters as measured on cobc 3.2"
owner: runtime-engineer
priority: low
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: [T0422]
claims: [crates/cobaltite-ir/src/conditions.rs]
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0422 (tasks/T0422-paren-numeric-vs-alnum.md Result; docs/evidence/README.md#number-in-parentheses-vs-characters-t0422). cobc 3.2 accepts `(N) = "012"` under 5 -std values, comparing the value as moved to digits of its own size. For GC dialects register a measured unspecified point (accepted at measured, refused by default) after measuring the size of expression results like (N+1) on cobc. MF/ISO/IBM keep the refusal.

## Time

## Log

- 2026-12-25 pm: created from T0422.

## Result

## Notes for others
