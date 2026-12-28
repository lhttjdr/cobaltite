---
id: T0908
title: Pro*COBOL - PIC X(32767) with PICX=VARCHAR2 gives ORA-06502 for its last bytes
short: 最长字符变量的末尾字节
state: planned
priority: high
owner: procobol-engineer
worktree:
branch:
depends: [T0659, T0906]
claims: []
size: S
estimate_h: 1
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Open point 1 of T0659 (its Result): PIC X(32767) with PICX=VARCHAR2 and NLS_LANG in the set of the database: the last 3 bytes (AL32UTF8) or the last byte (JA16SJIS) give ORA-06502 in run, compiled programs and Java, where a Pro*COBOL program runs. A bind sized in bytes may correct it. Neighbours: PICX=CHARF, VARCHAR items, RAW, host tables, the national set.

## Cases

## Log

## Result
