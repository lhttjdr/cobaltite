---
id: T1179
title: OpenTP1: a call needs known bytes only where it reads them
short: OpenTP1：只检查实际用到的字节
state: todo
priority: medium
size: M
estimate_h: 4
depends: [T1141, T0614]
claims: []
progress: 0
updated: 2026-12-30 13:10
parent: T1141
kind: code
phases: [study, design, code, unit]
---

## Brief

Slice 3 of studies/T1141.md (two parts, 2 h each): first a table of the 73 request codes with what each reads and writes, by its page, then the accessor of T1141.
