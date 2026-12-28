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
progress: 85
batch: 294
---

## Brief

With the directive TRACE, `READY TRACE.` with its full stop alone on a line is taken as a directive line and dropped without a word. Case MFD-32 (`defect`). Find the pages of READY TRACE and RESET TRACE, correct the grammar, look at RESET TRACE and other statements a directive line can swallow. Golden full.

Found by T0709.

## Log

- 2026-12-29 06:33 runtime-engineer: code, tests, docs (en, zh, ja) and cases MFD-32, MFD-33 written, uncommitted, on 5ffa3efb9 (T0708/T0709). Run of the grammar crates, cli, java and golden full: golden passed, 6 tests failed by 4 causes (3 in the cases of T0958; `ENTER` after operands was taken for names, corrected in `verbPhrase`). Rerun on i-08c0835d41f384824, which ends at 06:52; the precheck may need another machine.

## Time

- 2026-12-29 04:54 start (merge of batch292 into 8ee1327a4 first)

## Result

## Notes for others
- 2026-12-29 04:58 stopped before its first edit: the returned points of T0708 and T0709 come first (coordinator); the merge of batch292 is resolved in the worktree. Found: the full stop is lost too with NOTRACE, so an IF before the line goes on (cobc ends it); ENTER has the same defect; EJECT, SKIP and TITLE do not end the IF with cobc -std=ibm and mf either
