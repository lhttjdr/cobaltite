---
id: T1121
title: VALUE with two literals is read as the BS2000 form in other dialects and the item gets no value
short: VALUE 1 1 被静默丢掉初值
state: planned
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree:
branch:
depends: [T1090]
claims: []
progress: 0
batch: 295
---

## Brief

01 N PIC S9 VALUE 1 1. is read as the BS2000 VALUE in MF, GC, IBM and ISO 1985; N gets no value without a word (only --strict names it). Other dialects refuse it with a message naming the page; BS2000 keeps it. Found by T1090 (its Notes).

## Log

## Time

## Result

## Notes for others
