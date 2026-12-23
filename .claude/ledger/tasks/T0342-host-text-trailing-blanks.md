---
id: T0342
title: "Pro*COBOL host_text: strip trailing blanks before decoding (PICX=VARCHAR2, 14-25), so a character cut before padding (X'82A08220..') becomes exact"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: [T0335, T0337]
claims: [crates/cobaltite-description/src/sql.rs (host_text), oracle tests]
evidence: T0335 Result (X'8220' in PIC X(2) stored as NULL; Pro*COBOL trims blanks first, Programmer's Guide 14-25); CHARSET EBCDIC blank is X'40'
updated: 2026-12-23
---

## Brief

Pro*COBOL removes trailing blanks of PIC X host variables before sending (PICX=VARCHAR2, 14-25); Cobaltite decodes first, so a lead byte left before blanks is refused where Oracle stores NULL or the shorter text. Trim by bytes first (mind EBCDIC X'40'), then decode; Rust and Java equal; tests on both containers; docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0335 Open.

## Result

## Notes for others
- 2026-12-23 17:17 pm: dispatched from main 46873e273; box down: code+tests now, test at next batched box.
