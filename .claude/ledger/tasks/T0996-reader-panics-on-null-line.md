---
id: T0996
title: A line with only x"00" in column 1 makes the reader panic
short: 读取含空字节的行时崩溃
state: planned
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-core/src/data.rs, crates/cobaltite-grammars (reading of lines)]
progress: 0
batch: 294
---

## Brief

crates/cobaltite-core/src/data.rs:393 panics for a line with only x"00" in column 1, in run and format (batch 292 build). Find what makes the empty or shifted range; the line is read or refused with its place. Tests at the reader for x"00" in column 1, 7, 8, 73, alone and with text, fixed, variable and free format, in run, check, format and graph. cobaltite-core: golden full.

## Log

## Time

## Result

## Notes for others
