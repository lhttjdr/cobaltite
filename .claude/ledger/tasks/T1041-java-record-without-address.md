---
id: T1041
title: Java, IBM: a record without an address passed to a program that does not use its parameter goes on, run ends
short: Java：传递无地址的记录
state: running
priority: high
size: S
estimate_h: 1
owner: java-engineer
worktree: koopa-rs-join-calls-294
branch:
depends: [T0940]
claims: [crates/cobaltite-java]
progress: 70
batch: 294
---

## Brief

CALLS-532 (defect, from T0940): run ends at the CALL, Java goes on. Correct Java, with the case in the three ways.

## Log


- 2026-12-29 09:06 Written (06): Java checks the record of each argument before the CALL (`check_have_storage`, `Cobol.hasStorage`). Fixture argument-without-address-ibm: right in run and compiled with the old binary. CALLS-532. Open: a subscript out of range in an argument which the called program does not use is probably not found in Java. worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.

## Time

## Result

## Notes for others
