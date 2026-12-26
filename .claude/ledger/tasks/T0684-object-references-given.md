---
id: T0684
title: Micro Focus - object references after RETURNING and in the description of the input
state: running
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.3
depends: [T0661]
---

## Brief

From "Fifth review" of tasks/T0661-*.md:

1. crates/cobaltite-description/src/given.rs:83: add `Kind::Object`, so that a non-ASCII text for an object reference is refused with a Shift_JIS or EUC-JP source too; test with `returning = '日'` (Rust and Java).
2. The class of a typed reference is not checked after RETURNING of CALL and INVOKE, though SET checks it (HRLHLHPDF620S008).
3. `rest = "spaces"` and `"initialized"` fill a reference with spaces, not NULL.

## Log

- 2026-12-26 15:03 pm: created from the review of T0661.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
