---
id: T1157
title: MOVE to a signed or binary item with BLANK WHEN ZERO panics (PIC S99, PIC 99 COMP)
short: BLANK WHEN ZERO：带符号或二进制数字项 MOVE 时崩溃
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
batch: 297
---

## Brief

Tried on 296: 01 X PIC S99 BLANK WHEN ZERO, MOVE 0 TO X panics at crates/cobaltite-runtime/src/moves.rs:227 (copy_from_slice) in MF, IBM, GC; PIC 99 COMP the same in MF and GC (IBM shows spaces). Study by pages: what each dialect says of the clause with S or COMP (refuse or meaning), all receivers (MOVE, INITIALIZE, arithmetic, READ INTO), run, compiled, Java. See studies/T1063.md.

## Log
- 2026-12-30 PM: decided on studies/T1157.md: refused before the run in all dialects, one place in semantics; all four cases here; S refused in OS/VS and ISO 1985 too; RM compile option S refused as "not yet". Small: the three proofs for the checker are done by the design and its review.

## Time

## Result

## Notes for others
