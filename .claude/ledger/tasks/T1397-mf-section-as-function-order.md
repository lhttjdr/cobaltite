---
id: T1397
title: "Micro Focus: a section used as a function which changes an item beside it gives a value by the order, without a word"
short: "Micro Focus：把节当函数用、又改了旁边的项时，结果取决于先后顺序，没有提示"
state: running
priority: high
size: S
estimate_h: 3
depends: [T1339]
after: [T1338]
owner: runtime-engineer
claims: []
kind: code
batch: -
phases: [study, design, code, unit]
---

## Brief

- `SEC (VALUE 4) + ONE (X)` where the section SEC sets X gives 108; taken in the other order it is 21. No message, run and compiled (T1339 author and reviewer, programs in ~/.cobaltite/scratch-moved/T1339-code/).
- Done: the rule of T1339 (what does more than compute stands alone, or beside items it cannot change) holds for sections used as functions too, by the same code, or the page which gives the order is followed. Guide in three languages, run, compiled, Java.

## Log

## Time

## Result

## Notes for others
