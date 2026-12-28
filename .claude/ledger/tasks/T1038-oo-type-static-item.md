---
id: T1038
title: Micro Focus classes: run refuses TYPE C::N and C::T(2)
short: MF 类：带 TYPE 或下标的静态项
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t1038-type-static
branch: t1038-type-static
depends: [T1032]
claims: [crates/cobaltite-ir, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

GUID-CF8F85BD allows TYPE C::N and a subscripted C::T(2); run refuses both. Also DFL-549: STATIC items of another class in the same file are told as member and not resolved. Rows and tests for run, compile and Java; the grammar part of x(1)::y(2) is T1033.

## Cases

Written before the code. Class C with a STATIC item N (level 88 C1), a table T, a group G, a level 78 M; statements in a method of C.

| Case | Input | Expected (run = compiled = Java unless said) |
| --- | --- | --- |
| T1 | MOVE TYPE C::N TO K; ADD 1 TO TYPE C::N; DISPLAY, IF, COMPUTE with it as sender | the item of the class, not the N of the method (GUID-CF8F85BD, HRLHLHCPRO01U992) |
| T2 | C::T(2), C::T(I), C::T(I + 1), TYPE C::T(2), as sender and receiver | the element |
| T3 | C::G::X(2), C::A(2:3), C::"N", TYPE C::M (level 78) | the element, the part, the item, the value |
| T4 | IF TYPE C::C1, IF C::C1 | the condition of N |
| T5 | SELF::N, SELF::T(2) with N in the object, SELF::"N", SELF::C1 | the item of the object, not the N of the method (GUID-C5989ABA) |
| T6 | SELF::Prop, a property or method | refused as now: `not supported: SELF::...` |
| T7 | C::T[0], subscript from 0 (GUID-FB81E549) | refused as now |
| T8 | COMPUTE TYPE C::N = 1, SET TYPE C::N TO 5 | do not parse as one operand: T1033 |
| T9 | TYPE D::N, D::N, D another class of the source, N STATIC and PUBLIC | run, compiled, Java: refused, "belongs to another program", before anything runs; no way there yet to the storage of another class |
| G1 | DFL-549: D::N, N OF D, TYPE D::G::X, N PUBLIC or INTERNAL (GUID-1DFADC8F: visible) | USES of N of D; no `member` |
| G2 | N without a word, or PRIVATE ("PRIVATE fields by default") | `member` |
| G3 | N PROTECTED: from a class which inherits from D, and from one which does not | USES; `member` |
| G4 | N without STATIC; a method of D named N | `member`; nothing |
| G5 | CLASS-CONTROL gives D another file than the class D of the source has (HRLHLHCLANU911: one definition for a class name) | `member` |
| G6 | from a program, not a class | as G1 |
| G7 | CICS ADDRESS EIB(ADDRESS OF DFHEIBLK) without such an item in the program; with a record of the program | nothing; `address` |

## Log

- Old binary, `run`: all of T1 to T5 are refused ("not supported: TYPE BANK::N", "not supported: SELF::N"), IF BANK::C1 "is not a condition".
- By reading: in the tree of T1032 `C::T(2)` and `C::A(2:3)` are already lowered, as the resolver now has the name and the IR takes it for a qualification with `::`. So the test of T1032 which expects the refusal of `BANK::T(2)` would fail, and its guide says the same wrong thing. Corrected in the patch of this task.

## Time

- 2026-12-29 08:16 → (open) runtime-engineer

## Result

## Notes for others
