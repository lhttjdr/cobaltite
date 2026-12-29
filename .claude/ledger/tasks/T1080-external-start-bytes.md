---
id: T1080
title: Start bytes of EXTERNAL records are our own choice and no registered point; Java does not warn about this in DECLARATIVES
short: EXTERNAL 记录的初始内容未登记
state: planned
priority: medium
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree:
branch:
depends: [T1034]
claims: [docs/unspecified-behaviour.md]
progress: 0
batch: 295
---

## Brief

HRLHLHPDF40R says the start value of an EXTERNAL record is undefined; we take bytes 0 without a word. Register a point (refuse only where the bytes are read before they are written, if that can be told, else a warning), all three ways. Second: the Java warning about this in DECLARATIVES (note of the review of T1034, T0940 log) is not done.

## Log

## Time

## Result

## Notes for others
