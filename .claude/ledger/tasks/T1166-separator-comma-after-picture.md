---
id: T1166
title: PICTURE followed by the separator comma or semicolon: the comma is taken into the picture
short: PIC 后的分隔逗号被当成图形
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t1166-comma
branch: t1166-comma
depends: []
claims: []
progress: 0
batch: 298
---

## Brief

Tried on 2026-12-30 with the binary of 296 in MF, IBM, ISO:1985 and GC: `01 X PIC 99, VALUE 5.` refused (numeric-edited), in MF it runs as an edited item; `PIC S99, COMP` and `PIC X(3), VALUE "AB"` refused in all four; `PIC S99, VALUE 5` crashes in MF (moves.rs:227). With a semicolon it is right. A comma followed by a space is a separator (HRLHLHCLANU904), a comma inside the string belongs to the picture (`9,999`).

## Log

## Time

## Result

## Notes for others

- 2026-12-30 PM: GC, `01 X PIC S99, .` (comma last in the entry) crashes too, with or without BLANK WHEN ZERO (review of T1157).
