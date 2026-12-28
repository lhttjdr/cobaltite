---
id: T0957
title: Micro Focus - READY TRACE. alone on a line is dropped without a word under TRACE
short: MF READY TRACE 单独一行被丢掉
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t0957-mf-small
branch: t0957-mf-small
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

- 2026-12-29 04:54 start (merge of batch292 into 8ee1327a4 first)

## Result

## Notes for others
- 2026-12-29 04:58 stopped before its first edit: the returned points of T0708 and T0709 come first (coordinator); the merge of batch292 is resolved in the worktree. Found: the full stop is lost too with NOTRACE, so an IF before the line goes on (cobc ends it); ENTER has the same defect; EJECT, SKIP and TITLE do not end the IF with cobc -std=ibm and mf either
