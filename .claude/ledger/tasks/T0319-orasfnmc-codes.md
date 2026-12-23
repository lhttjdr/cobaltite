---
id: T0319
title: "ORACA ORASFNMC (file name) in the source encoding bytes, cut before a character"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0319-orasfnmc
branch: t0319-orasfnmc
depends: T0315
claims: crates/cobaltite-description sql.rs (ORACA), Java ORACA write, tests, docs/input.md ORACA section
evidence: tasks/T0315-orastxtc-codes.md (Open); Pro*COBOL Programmer's Guide 19, 8.4.5.8, Figure 8-3
updated: 2026-12-23
---

## Brief

After T0315, ORASTXTC holds the statement bytes; ORASFNMC (the file name) is still the first 70 bytes of UTF-8. Make it the bytes of the name in the source/NLS encoding as the manual describes, cut before a character, same in interpreter, native and Java; test with a Japanese file name citing the page; docs en/zh/ja.

## Time
- 2026-12-23 11:49 → (open) procobol-engineer

## Log

- 2026-12-23 pm: created from T0315 Open.

## Result

## Notes for others
- 2026-12-23 11:48 pm: dispatched from t0315-orastxtc-codes d5b1e6ccc.
