---
id: T1148
title: Micro Focus: STOP RUN RETURNING/GIVING an integer is refused; PERFORM FUNCTION ... TIMES runs though the page wants an item
short: MF：STOP RUN RETURNING 整数被拒
state: dropped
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

STOP RUN RETURNING 3 and GIVING 3 stop with 'not supported' for MF; the page qki1742952401931 (VC 12.0) allows an integer: check it in the older versions as well, and with a size and with other forms. PERFORM FUNCTION INTEGER (2.5) TIMES runs; xgo1742952254119 wants an item of the Data Division: look whether other pages allow a function there before anything is refused.

## Log

## Time

## Result

## Notes for others

- 2026-12-29 PM: dropped. STOP RUN RETURNING 3 runs in batch 296; it was tried with an older binary. PERFORM FUNCTION ... TIMES is a line in found.md.
