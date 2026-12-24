---
id: T0427
title: "After `A = 1 OR F-ON`, the subject and operator still carry into a later `AND = 3`"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 70
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0427-abbrev-carry
branch: t0427-abbrev-carry
depends: T0423
claims: crates/cobaltite-ir/src/conditions.rs
---

## Brief

From the T0423 review (tasks/T0423-relation-with-condition-name.md, Log 03:40): after a complete simple condition (`A = 1 OR F-ON`), the Reader still carries the implied subject and operator into a later abbreviated `AND = 3`. HRLHLHPDF60Q says the insertion ends at a complete simple condition, so `IF A = 1 OR F-ON AND = 3` may be accepted wrongly (silent wrong result). Confirm with a program test; refuse with the page (per dialect) or follow cobc 3.2 for GC per the unspecified policy. From the T0423 tip.

## Time

- 2026-12-25 03:54 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0423 review doubt.

- 2026-12-25 04:05 confirmed: cobaltite carried A and = past F-ON (A = 1 OR F-ON AND = 3 compared A with 3); HRLHLHPDF60Q, ANSI 85 6.3.3 VI-61, ISO 2001 8.8.4.2.4.3 GR1, IBM 4.2 LR rule 10b p. 297 (names condition-name), ACU 8.1.3 6.3.8 p. 6-16 end insertion. cobc 3.2 (default, mf, ibm, cobol85) carries in all 11 forms tried -> new GC point UDT045 (measured carried). Code: Reader.ended + Lowerer::carried_past_condition_name; tests + docs written; merged T0423 93bfbe3d1. EC2 run next.

## Result

## Notes for others
- 2026-12-25 03:54 pm: dispatched from T0423 tip 2e170df79.
