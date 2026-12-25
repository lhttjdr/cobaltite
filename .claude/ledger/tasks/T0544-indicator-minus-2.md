---
id: T0544
title: "Pro*COBOL: indicator -2 (length too large for the indicator) not done; host variable written before the 'does not fit' stop"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
updated: 2026-12-25 18:40
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0541-raw-varraw
branch: t0541-raw-varraw
depends: T0518
claims: description sql fitted/cut paths (text and RAW), Java equivalent
---

## Brief

From the T0518 review (tasks/T0518-raw-length-mismatch.md, Log 16:59): Pro*COBOL 10.2 p. 4-19 says the indicator gets -2 when the original length does not fit in it. Cobaltite cuts a LONG RAW (or text) longer than a PIC S9(4) COMP indicator can hold, writes the host variable, and then stops with "does not fit": something is written before the refusal, and the documented -2 is not given. Implement -2 as the page says (text and RAW alike), Rust and Java equal, tests naming 4-19 with the database and the answers. Start after T0518 is merged.

## Time

- 2026-12-25 18:40 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0518 review.

## Result

## Notes for others
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0541-raw-varraw. One agent: T0541, T0544, T0542.
