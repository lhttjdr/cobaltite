---
id: T0995
title: Java, IBM rules - the subscript of READ INTO is not checked for undefined bytes
short: Java：READ INTO 下标未检查
state: dropped
priority: medium
size: S
estimate_h: 1
owner: java-engineer
worktree:
branch:
depends: [T0794]
claims: [crates/cobaltite-java files]
progress: 0
batch: 298
---

## Brief

run checks the subscript of the INTO item of READ for undefined bytes, Java does not (found in T0794). The same check and a test which compares the ways; look at RETURN INTO, WRITE FROM and REWRITE FROM too.

## Log

- 2026-12-29 pm: joined to T1125 (same root); its brief, rows and pages count there.

## Time

## Result

## Notes for others
