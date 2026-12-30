---
id: T1160
title: Program pointers: Java ends for a pointer to a separate program when the caller contains one of that name; SET P TO ENTRY of a library routine gives an address without a word
short: 程序指针：Java 找错同名程序、库例程地址不报
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: ../koopa-rs-t1160-library-address
branch: t1160-library-address
depends: [T1108]
claims: []
progress: 0
batch: 302
---

## Brief

Two existing defects found by the design of T1108 (its task file, Notes): (1) Java 'P is not among the programs'; (2) SET P TO ENTRY "MQCONN" gives an error-procedure address without a word.

## Log

## Time
- 2026-12-30 12:48 → (open) runtime-engineer

## Result

## Notes for others

## Decision of the PM, 2026-12-30 12:45
Part 1 (Java, namesake) is done by T1108 (PGA-119). Part 2, D1: (c): the message at the CALL is corrected and a warning comes before the run; valid programs do not stop.
