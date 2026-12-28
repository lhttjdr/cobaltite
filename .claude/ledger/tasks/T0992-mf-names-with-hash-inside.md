---
id: T0992
title: Micro Focus - data names with # inside or a digit after it
short: MF：名字中间有 # 的数据项
state: planned
priority: high
size: S
estimate_h: 2
owner: manual-researcher
worktree:
branch:
depends: [T0974]
claims: [lexer, crates/cobaltite-grammars]
progress: 0
batch: 294
---

## Brief

a#c is only answered by the misleading message that the length of MSG is not known; #1st is not read as a name. Find whether Micro Focus allows them (rules for user-defined words, NATIONAL characters of IBM), then read them or refuse with a message which says so.

## Log

## Time

## Result

## Notes for others
