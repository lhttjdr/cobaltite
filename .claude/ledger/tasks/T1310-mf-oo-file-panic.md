---
id: T1310
title: MF: run panics when methods use a file described in the OBJECT paragraph
short: MF 面向对象：方法使用 OBJECT 段里的文件时崩溃
state: doing
priority: high
size: S
estimate_h: 2
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1309
branch: t1309
depends: []
claims: []
progress: 0
---

## Brief

Found by the design review of T1298 (2026-12-31), binary of 12-30: run ends with exit code 101, interp/src/files.rs:131, 'it and those around it were called', when methods use a file described in the OBJECT paragraph; check says nothing. Program: /home/demo/tmp/T1298-r/t5.py, first and third case. Look at compiled and Java too.

## Log

## Time

## Result

## Notes for others
