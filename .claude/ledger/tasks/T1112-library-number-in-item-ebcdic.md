---
id: T1112
title: MF: CALL of a routine number held in an item under CHARSET"EBCDIC" is read as a letter
short: EBCDIC 下按编号调用库例程取错
state: blocked
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1112-number-in-item
branch: t1112-number-in-item
depends: [T1042]
claims: []
progress: 100
batch: 295
---

## Brief

X"91" in an item under CHARSET"EBCDIC" is read as the letter j (row LIB-149 of T1042). The literal is correct since T1042. Run, compiled, Java, check and graph.

## Log

## Time

- 2026-12-29 11:59 → 12:06 runtime-engineer (with T1042)

## Result
- 2026-12-29: done in the patch of T1042 (LIB-149 to 162); nothing of its own to merge.

## Notes for others
