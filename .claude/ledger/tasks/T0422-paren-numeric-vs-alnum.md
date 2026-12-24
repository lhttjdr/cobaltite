---
id: T0422
title: "(N) compared with an alphanumeric item: refusal cites no page; GC accepts"
owner: manual-researcher
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0422-n-vs-alnum-page
branch: t0422-n-vs-alnum-page
depends: T0418
claims: crates/cobaltite-ir/src/conditions.rs
---

## Brief

IF (N) = Z / EVALUATE (N) WHEN (Z), N numeric, Z alphanumeric: Cobaltite refuses ('an arithmetic expression cannot be compared with characters', no page). cobc 3.2 accepts and finds them equal. Research per dialect (MF, ISO85, IBM, GC) what the manuals say; then fix (GC per cobc measurement) or cite the page in the refusal.

## Time

## Log

- 2026-12-25 pm: created from T0418 report (tasks/T0418-evaluate-paren-structural.md, Result/report).

## Result

## Notes for others
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
