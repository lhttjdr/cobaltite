---
id: T0315
title: "ORACA ORASTXTC holds the statement bytes (as SQLGLS), not the first 70 characters"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: planned
worktree: ../koopa-rs-t0315-orastxtc-codes
branch: t0315-orastxtc-codes
depends: T0300 (LastStatement codes)
claims: crates/cobaltite-description sql.rs (ORACA), interp/native/Java ORACA writes, tests, docs/input.md
evidence: tasks/T0300-sqlgls-codes.md (Open); Pro*COBOL Programmer's Guide 10.2 ORACA chapter (ORASTXTC)
updated: 2026-12-23
---

## Brief

input.md says ORASTXTC holds the statement text SQLGLS gives. After T0300, SQLGLS gives the bytes Pro*COBOL holds (source codes, NLS_LANG set, cut before a character); ORASTXTC still saves the first 70 characters. Check the ORACA page for its length and cut rule, make interpreter, native and Java write the same bytes, refuse where SQLGLS refuses, test with a Shift_JIS two-code literal citing the page, docs en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0300 Open.

## Result

## Notes for others
