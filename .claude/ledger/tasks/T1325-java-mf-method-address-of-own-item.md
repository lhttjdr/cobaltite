---
id: T1325
title: Java: the class of a Micro Focus method which uses the address of an item of its own does not compile
short: Java：MF 方法取自身项地址时，生成的类编译不过
state: todo
priority: high
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: [T1140]
claims: []
progress: 0
batch: -
---

## Brief

Found by T1140, on main too, without REDEFINES: object.forgetStorage() names a variable which is not there. Three cases of T1140 have java wrong for it. Log: selfcheck/T1140-logs/code-java-method.log.

## Log

## Time

## Result

## Notes for others
