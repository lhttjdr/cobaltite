---
id: T1318
title: Java keeps spaces and a null at the end of a file name
short: Java：文件名末尾的空格和空字符没去掉
state: todo
priority: high
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by T1298 (FILES-1371q, 1371u, branch t1298). ASSIGN to a literal or item 'stdout ' becomes a file of that name and z'stdout' stops at OPEN in Java, where run writes to the standard output. Look at every place where Java takes a file name (OPEN, DELETE FILE, CBL_ routines, SORT).

## Log

## Time

## Result

## Notes for others
