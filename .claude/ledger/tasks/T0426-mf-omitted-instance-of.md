---
id: T0426
title: "MF: implement IS OMITTED and INSTANCE OF conditions (now refused)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0426-mf-omitted-instance-of
branch: t0426-mf-omitted-instance-of
depends: T0418, T0423
claims: crates/cobaltite-ir/src/conditions.rs
---

## Brief

T0418 refuses IS OMITTED (HRLHLHPDF60L, ISO FCD 2001 8.8.4.1.7) and INSTANCE OF (HRLHLHPDF60M) with their pages; the author notes both are fully specified in the MF manual. Implement them in the interpreter (and Java, or list as not yet) with tests naming the pages.

## Time

## Log

- 2026-12-25 pm: created from T0418 report.

## Result

## Notes for others
- 2026-12-25 05:03 pm: dispatched (user: medium too, code first). Box is down; each start needs user approval via the PM. When only tests are left write "waiting for box" in the Log and report.
