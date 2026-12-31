---
id: T1391
title: "Micro Focus: CHAIN USING into a numeric parameter that a longer record redefines writes the value over the whole longer record"
short: "Micro Focus：CHAIN USING 的数值参数被更长的记录重定义时，得到 000"
state: doing
owner: runtime-engineer
worktree: koopa-rs-t1391
branch: t1391
priority: high
size: S
estimate_h: 2
depends: [T1369]
claims: [crates/cobaltite-interp/, crates/cobaltite-native/]
---

## Brief

- `01 P PIC 9(3). 01 Q REDEFINES P PIC X(10).` shows 000 after CHAIN USING 123 (run and compiled; on main too, found by T1369). Expected 123.
- Ask the same for every other place which writes a parameter by the length of the storage instead of the item (first program of a run, CALL, entry points). Row beside CALLS-2015.

## Log

## Time

## Result

## Notes for others
