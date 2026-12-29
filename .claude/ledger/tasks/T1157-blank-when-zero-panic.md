---
id: T1157
title: MOVE to a signed or binary item with BLANK WHEN ZERO panics (PIC S99, PIC 99 COMP)
short: BLANK WHEN ZERO：带符号或二进制数字项 MOVE 时崩溃
state: planned
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree:
branch:
depends: []
claims: []
progress: 0
batch: 297
---

## Brief

Tried on 296: 01 X PIC S99 BLANK WHEN ZERO, MOVE 0 TO X panics at crates/cobaltite-runtime/src/moves.rs:227 (copy_from_slice) in MF, IBM, GC; PIC 99 COMP the same in MF and GC (IBM shows spaces). Study by pages: what each dialect says of the clause with S or COMP (refuse or meaning), all receivers (MOVE, INITIALIZE, arithmetic, READ INTO), run, compiled, Java. See studies/T1063.md.

## Log

## Time

## Result

## Notes for others
