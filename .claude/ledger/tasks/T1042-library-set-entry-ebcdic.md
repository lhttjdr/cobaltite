---
id: T1042
title: Micro Focus library: check and lint do not tell SET TO ENTRY of a routine, a number under CHARSET EBCDIC is not recognised
short: MF 库例程：SET TO ENTRY 与 EBCDIC
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1042-set-entry-numbers
branch: t1042-set-entry-numbers
depends: [T1020]
claims: [crates/cobaltite-lint, crates/cobaltite-semantics]
progress: 75
batch: 295
---

## Brief

LIB-069: SET ... TO ENTRY of a routine we do not have is told by run, not by check and lint. LIB-129: a routine given by number (X91) is not recognised under CHARSET EBCDIC. Correct both, rows and tests.

## Log

- 2026-12-29 11:20 runtime-engineer: worktree from cc1a57c89; code only, no machine.

## Time

- 2026-12-29 11:20 → 11:29 runtime-engineer (code, tests, docs; nothing built)

## Result

Written in full, uncommitted; never compiled. check and lint tell `SET ... TO ENTRY`; a literal number keeps its byte with CHARSET"EBCDIC". Not done: X"91" in an item with CHARSET"EBCDIC" is still the letter j (row LIB-149, defect). Shares `crates/cobaltite-semantics/src/calls.rs` with T1022 and T1023.

## Notes for others
