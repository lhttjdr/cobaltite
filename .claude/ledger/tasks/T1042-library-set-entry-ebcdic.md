---
id: T1042
title: Micro Focus library: check and lint do not tell SET TO ENTRY of a routine, a number under CHARSET EBCDIC is not recognised
short: MF 库例程：SET TO ENTRY 与 EBCDIC
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T1020]
claims: [crates/cobaltite-lint, crates/cobaltite-semantics]
progress: 0
batch: 294
---

## Brief

LIB-069: SET ... TO ENTRY of a routine we do not have is told by run, not by check and lint. LIB-129: a routine given by number (X91) is not recognised under CHARSET EBCDIC. Correct both, rows and tests.

## Log

## Time

## Result

## Notes for others
