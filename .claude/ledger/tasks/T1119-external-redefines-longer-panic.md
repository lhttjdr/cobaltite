---
id: T1119
title: A record that redefines a shorter EXTERNAL record panics the interpreter
short: EXTERNAL 记录被更长的 REDEFINES 时崩溃
state: planned
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1119-external-redefines
branch: t1119-external-redefines
depends: []
claims: []
progress: 0
batch: 295
---

## Brief

Crash on main: 01 X PIC X(6) EXTERNAL. 01 Y REDEFINES X PIC X(12). crates/cobaltite-interp/src/lib.rs:1763, "range end index 16 out of range". Read the pages first (may a level 01 REDEFINES be longer, and with EXTERNAL), then run, compiled and Java, with rows.

## Log

- 2026-12-29 12:22 stopped by the coordinator before any code. Read so far: HRLHLHPDF40K lets a level 01 redefinition be longer, and room for the longer one is reserved. Lowerer::external (crates/cobaltite-ir/src/lower.rs) takes the size from the item alone, not from its redefinitions. Not read yet: the EXTERNAL page, and X3.23-1985 on the size of a redefinition of an EXTERNAL record.

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)

## Result

## Notes for others
