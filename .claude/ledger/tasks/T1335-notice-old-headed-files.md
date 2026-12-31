---
id: T1335
title: OPEN notices a file which an earlier Cobaltite wrote with headers
short: 打开旧版写出的带头部文件时提示，避免写坏
state: todo
priority: medium
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: [T1317]
claims: []
progress: 0
batch: -
---

## Brief

Open point of the design of T1317: after the correction OPEN EXTEND appends bare records to an old headed file without a word. Micro Focus: one condition at OPEN (header bytes), its Java copy, rows, a page search for the header, the false hit; IBM and ISO 1985 only a warning, 1.5 h more, OPEN reads the whole file.

## Log

## Time

## Result

## Notes for others
