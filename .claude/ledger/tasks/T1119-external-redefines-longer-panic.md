---
id: T1119
title: A record that redefines a shorter EXTERNAL record panics the interpreter
short: EXTERNAL 记录被更长的 REDEFINES 时崩溃
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

Crash on main: 01 X PIC X(6) EXTERNAL. 01 Y REDEFINES X PIC X(12). crates/cobaltite-interp/src/lib.rs:1763, "range end index 16 out of range". Read the pages first (may a level 01 REDEFINES be longer, and with EXTERNAL), then run, compiled and Java, with rows.

## Log

## Time

## Result

## Notes for others
