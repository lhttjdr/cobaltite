---
id: T1112
title: MF: CALL of a routine number held in an item under CHARSET"EBCDIC" is read as a letter
short: EBCDIC 下按编号调用库例程取错
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [T1042]
claims: []
progress: 0
batch: 295
---

## Brief

X"91" in an item under CHARSET"EBCDIC" is read as the letter j (row LIB-149 of T1042). The literal is correct since T1042. Run, compiled, Java, check and graph.

## Log

## Time

## Result

## Notes for others
