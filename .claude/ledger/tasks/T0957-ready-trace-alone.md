---
id: T0957
title: Micro Focus - READY TRACE. alone on a line is dropped without a word under TRACE
short: MF READY TRACE 单独一行被丢掉
state: planned
priority: high
size: S
estimate_h: 1.5
owner: grammar-engineer
worktree:
branch:
depends: [T0709]
claims: [crates/cobaltite-grammars/kg/Directives.kg]
progress: 0
batch: 294
---

## Brief

With the directive TRACE, `READY TRACE.` with its full stop alone on a line is taken as a directive line and dropped without a word. Case MFD-32 (`defect`). Find the pages of READY TRACE and RESET TRACE, correct the grammar, look at RESET TRACE and other statements a directive line can swallow. Golden full.

Found by T0709.

## Log

## Time

## Result

## Notes for others
